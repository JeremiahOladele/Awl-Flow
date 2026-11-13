use awl_core::{Rect, ShaderField};
use std::mem::size_of;
use windows::{
    Win32::{
        Foundation::{E_BOUNDS, E_FAIL},
        Graphics::{
            Direct3D::{Fxc::*, *},
            Direct3D11::*,
        },
    },
    core::*,
};

const MAX_BOXES: usize = 256;
const MAX_WINDOWS: usize = 256;
const MAX_SECTIONS: usize = 32;
const MAX_OPAQUE: usize = 256;
const MAX_GUARDS: usize = 1024;

const HLSL: &str = r#"
cbuffer Field : register(b0) {
 float4 screen; float4 band; float4 tint; uint4 counts0; uint4 counts1;
 float4 params0; float4 params1; float4 legacy;
 float4 boxes[256]; float4 windows[256]; float4 sections[32]; float4 sectionMeta[32];
 float4 opaqueRects[256]; float4 guards[1024];
};
Texture2D<float4> labelTexture : register(t0);
SamplerState labelSampler : register(s0);
float sdBox(float2 p,float4 b,float r) {
 float2 q=abs(p-b.xy)-b.zw+r;
 return length(max(q,0))+min(max(q.x,q.y),0)-r;
}
float sminOrdered(float a,float b,float k) {
 if(k<=0)return min(a,b);
 float h=max(k-abs(a-b),0)/k;
 return min(a,b)-h*h*k/4;
}
float ease(float t){t=saturate(t);return t*t*(3-2*t);}
bool excluded(float2 p) {
 if(counts1.z!=0)return true;
 for(uint i=0;i<counts0.w;i++) {
  float4 r=opaqueRects[i]; if(p.x>=r.x&&p.y>=r.y&&p.x<=r.z&&p.y<=r.w)return true;
 }
 return false;
}
float orderedField(float2 p) {
 float db=1e9;
 for(uint bi=0;bi<counts0.x;bi++)db=sminOrdered(db,sdBox(p,boxes[bi],params0.x),params0.y);
 for(uint wi=0;wi<counts0.y;wi++)db=-sminOrdered(-db,sdBox(p,windows[wi],params0.z),params0.w);
 float u=db;
 if(counts1.y!=0)u=sminOrdered(u,sdBox(p,legacy,20),40);
 for(uint si=0;si<counts0.z;si++)u=sminOrdered(u,sdBox(p,sections[si],sectionMeta[si].x),params1.x);
 float w0=0,w1=0,w2=0,w3=0;
 for(uint gi=0;gi<counts1.x;gi++) {
  float4 g=guards[gi]; uint edge=(uint)g.w; float along=(edge==0||edge==2)?p.x:p.y;
  if(along>g.x&&along<g.y) {
   float v=ease((along-g.x)/g.z)*ease((g.y-along)/g.z);
   if(edge==0)w0=max(w0,v);else if(edge==1)w1=max(w1,v);else if(edge==2)w2=max(w2,v);else w3=max(w3,v);
  }
 }
 float screenDistance=min(min(p.x,p.y),min(screen.x-p.x,screen.y-p.y));
 float fillet;
 if(w0==0&&w1==0&&w2==0&&w3==0)fillet=sminOrdered(db,screenDistance,params1.y);
 else {
  fillet=sminOrdered(db,p.y,params1.y*(1-w0));
  fillet=min(fillet,sminOrdered(db,screen.x-p.x,params1.y*(1-w1)));
  fillet=min(fillet,sminOrdered(db,screen.y-p.y,params1.y*(1-w2)));
  fillet=min(fillet,sminOrdered(db,p.x,params1.y*(1-w3)));
 }
 return min(fillet,u);
}
struct VSOut { float4 position:SV_POSITION; };
VSOut vsMain(uint id:SV_VertexID) {
 float2 p=id==0?float2(-1,-1):(id==1?float2(-1,3):float2(3,-1));
 VSOut o;o.position=float4(p,0,1);return o;
}
float4 psMain(VSOut input):SV_TARGET {
 float2 local=input.position.xy;
 float2 p=(band.xy+local)/params1.z;
 if(excluded(p))return 0;
 float d=orderedField(p);
 float gradient=max(length(float2(ddx(d),ddy(d))),1e-4);
 float coverage=saturate(0.5-d/gradient);
 float4 base=float4(tint.rgb*tint.a,tint.a)*coverage;
 float2 uv=local/band.zw;
 float4 label=labelTexture.Sample(labelSampler,uv)*coverage;
 return label+base*(1-label.a);
}
float4 psDistance(VSOut input):SV_TARGET {
 float2 p=(band.xy+input.position.xy)/params1.z;
 float d=excluded(p)?1e9:orderedField(p);
 return float4(d,0,0,1);
}
"#;

#[repr(C)]
struct Constants {
    screen: [f32; 4],
    band: [f32; 4],
    tint: [f32; 4],
    counts0: [u32; 4],
    counts1: [u32; 4],
    params0: [f32; 4],
    params1: [f32; 4],
    legacy: [f32; 4],
    boxes: [[f32; 4]; MAX_BOXES],
    windows: [[f32; 4]; MAX_WINDOWS],
    sections: [[f32; 4]; MAX_SECTIONS],
    section_meta: [[f32; 4]; MAX_SECTIONS],
    opaque: [[f32; 4]; MAX_OPAQUE],
    guards: [[f32; 4]; MAX_GUARDS],
}
impl Default for Constants {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

pub(crate) struct GpuPipeline {
    context: ID3D11DeviceContext,
    vertex: ID3D11VertexShader,
    pixel: ID3D11PixelShader,
    distance_pixel: ID3D11PixelShader,
    constants: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    disjoint: ID3D11Query,
    timestamp_start: ID3D11Query,
    timestamp_end: ID3D11Query,
}
pub(crate) enum ShaderOutput {
    Color([f32; 4]),
    Distance,
}

fn compile(entry: PCSTR, target: PCSTR) -> Result<Vec<u8>> {
    unsafe {
        let mut code = None;
        let mut errors = None;
        if let Err(error) = D3DCompile(
            HLSL.as_ptr().cast(),
            HLSL.len(),
            s!("Awl B3-GPU embedded shader"),
            None,
            None,
            entry,
            target,
            D3DCOMPILE_OPTIMIZATION_LEVEL3 | D3DCOMPILE_WARNINGS_ARE_ERRORS,
            0,
            &mut code,
            Some(&mut errors),
        ) {
            let message = errors.map_or_else(
                || error.message(),
                |blob| {
                    String::from_utf8_lossy(std::slice::from_raw_parts(
                        blob.GetBufferPointer().cast::<u8>(),
                        blob.GetBufferSize(),
                    ))
                    .into_owned()
                },
            );
            return Err(Error::new(error.code(), message));
        }
        let code =
            code.ok_or_else(|| Error::new(E_FAIL, "shader compiler returned no bytecode"))?;
        Ok(
            std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize())
                .to_vec(),
        )
    }
}
type CompiledBytecode = (Vec<u8>, Vec<u8>, Vec<u8>);
static BYTECODE: std::sync::OnceLock<std::result::Result<CompiledBytecode, String>> =
    std::sync::OnceLock::new();

unsafe fn query(device: &ID3D11Device, kind: D3D11_QUERY) -> Result<ID3D11Query> {
    let mut query = None;
    unsafe {
        device.CreateQuery(
            &D3D11_QUERY_DESC {
                Query: kind,
                MiscFlags: 0,
            },
            Some(&mut query),
        )?;
    }
    query.ok_or_else(|| Error::new(E_FAIL, "D3D query absent"))
}
impl GpuPipeline {
    pub(crate) fn new(device: &ID3D11Device, context: ID3D11DeviceContext) -> Result<Self> {
        let (vs, ps, distance) = BYTECODE
            .get_or_init(|| {
                let vs = compile(s!("vsMain"), s!("vs_5_0")).map_err(|e| e.to_string())?;
                let ps = compile(s!("psMain"), s!("ps_5_0")).map_err(|e| e.to_string())?;
                let distance =
                    compile(s!("psDistance"), s!("ps_5_0")).map_err(|e| e.to_string())?;
                Ok((vs, ps, distance))
            })
            .as_ref()
            .map_err(|e| Error::new(E_FAIL, e.as_str()))?;
        unsafe {
            let mut vertex = None;
            let mut pixel = None;
            let mut distance_pixel = None;
            device.CreateVertexShader(vs, None, Some(&mut vertex))?;
            device.CreatePixelShader(ps, None, Some(&mut pixel))?;
            device.CreatePixelShader(distance, None, Some(&mut distance_pixel))?;
            let mut constants = None;
            device.CreateBuffer(
                &D3D11_BUFFER_DESC {
                    ByteWidth: size_of::<Constants>() as u32,
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                    ..Default::default()
                },
                None,
                Some(&mut constants),
            )?;
            let mut sampler = None;
            device.CreateSamplerState(
                &D3D11_SAMPLER_DESC {
                    Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                    AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                    ComparisonFunc: D3D11_COMPARISON_NEVER,
                    MinLOD: 0.,
                    MaxLOD: f32::MAX,
                    ..Default::default()
                },
                Some(&mut sampler),
            )?;
            Ok(Self {
                context,
                vertex: vertex.ok_or_else(|| Error::new(E_FAIL, "vertex shader absent"))?,
                pixel: pixel.ok_or_else(|| Error::new(E_FAIL, "pixel shader absent"))?,
                distance_pixel: distance_pixel
                    .ok_or_else(|| Error::new(E_FAIL, "distance shader absent"))?,
                constants: constants.ok_or_else(|| Error::new(E_FAIL, "constant buffer absent"))?,
                sampler: sampler.ok_or_else(|| Error::new(E_FAIL, "sampler absent"))?,
                disjoint: query(device, D3D11_QUERY_TIMESTAMP_DISJOINT)?,
                timestamp_start: query(device, D3D11_QUERY_TIMESTAMP)?,
                timestamp_end: query(device, D3D11_QUERY_TIMESTAMP)?,
            })
        }
    }
    fn constants(field: &ShaderField, band: Rect, color: [f32; 4]) -> Result<Constants> {
        if field.boxes.len() > MAX_BOXES
            || field.windows.len() > MAX_WINDOWS
            || field.sections.len() > MAX_SECTIONS
            || field.opaque.len() > MAX_OPAQUE
            || field.guards.len() > MAX_GUARDS
        {
            return Err(Error::new(E_BOUNDS, "shader field budget exceeded"));
        }
        let mut value = Constants {
            screen: [field.width, field.height, 0., 0.],
            band: [
                (band.x - field.outer.x) as f32,
                (band.y - field.outer.y) as f32,
                band.width as f32,
                band.height as f32,
            ],
            tint: color,
            counts0: [
                field.boxes.len() as u32,
                field.windows.len() as u32,
                field.sections.len() as u32,
                field.opaque.len() as u32,
            ],
            counts1: [
                field.guards.len() as u32,
                u32::from(field.legacy.is_some()),
                u32::from(field.covered),
                0,
            ],
            params0: [
                field.border_radius,
                field.inner_blend,
                field.window_radius,
                field.window_smoothing,
            ],
            params1: [
                field.section_merge,
                field.fillet_cap,
                field.dpi as f32 / 96.,
                0.,
            ],
            legacy: field.legacy.unwrap_or_default(),
            ..Default::default()
        };
        value.boxes[..field.boxes.len()].copy_from_slice(&field.boxes);
        value.windows[..field.windows.len()].copy_from_slice(&field.windows);
        value.opaque[..field.opaque.len()].copy_from_slice(&field.opaque);
        for (to, from) in value.sections.iter_mut().zip(&field.sections) {
            *to = from.bounds;
        }
        for (to, from) in value.section_meta.iter_mut().zip(&field.sections) {
            to[0] = from.radius;
        }
        for (to, from) in value.guards.iter_mut().zip(&field.guards) {
            *to = [from.start, from.end, from.taper, from.edge as f32];
        }
        Ok(value)
    }
    pub(crate) unsafe fn begin_timing(&self) {
        unsafe {
            self.context.Begin(&self.disjoint);
            self.context.End(&self.timestamp_start);
        }
    }
    pub(crate) unsafe fn end_timing(&self) {
        unsafe {
            self.context.End(&self.timestamp_end);
            self.context.End(&self.disjoint);
        }
    }
    pub(crate) unsafe fn read_timing(&self) -> Option<u128> {
        unsafe {
            let mut disjoint = D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default();
            let mut start = 0u64;
            let mut end = 0u64;
            self.context
                .GetData(
                    &self.disjoint,
                    Some(&mut disjoint as *mut _ as *mut _),
                    size_of::<D3D11_QUERY_DATA_TIMESTAMP_DISJOINT>() as u32,
                    D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32,
                )
                .ok()?;
            self.context
                .GetData(
                    &self.timestamp_start,
                    Some(&mut start as *mut _ as *mut _),
                    size_of::<u64>() as u32,
                    D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32,
                )
                .ok()?;
            self.context
                .GetData(
                    &self.timestamp_end,
                    Some(&mut end as *mut _ as *mut _),
                    size_of::<u64>() as u32,
                    D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32,
                )
                .ok()?;
            if disjoint.Disjoint.as_bool() || disjoint.Frequency == 0 || end <= start {
                return None;
            }
            Some(((end - start) as u128 * 1_000_000_000) / disjoint.Frequency as u128)
        }
    }
    pub(crate) unsafe fn draw(
        &self,
        device: &ID3D11Device,
        target: &ID3D11Texture2D,
        label: &ID3D11ShaderResourceView,
        field: &ShaderField,
        band: Rect,
        output: ShaderOutput,
    ) -> Result<()> {
        unsafe {
            let (color, distance_only) = match output {
                ShaderOutput::Color(color) => (color, false),
                ShaderOutput::Distance => ([0.; 4], true),
            };
            let constants = Self::constants(field, band, color)?;
            self.context.UpdateSubresource(
                &self.constants,
                0,
                None,
                &constants as *const _ as *const _,
                0,
                0,
            );
            let mut rtv = None;
            device.CreateRenderTargetView(target, None, Some(&mut rtv))?;
            let rtv = rtv.ok_or_else(|| Error::new(E_FAIL, "render target view absent"))?;
            self.context.OMSetRenderTargets(Some(&[Some(rtv)]), None);
            self.context.RSSetViewports(Some(&[D3D11_VIEWPORT {
                Width: band.width as f32,
                Height: band.height as f32,
                MinDepth: 0.,
                MaxDepth: 1.,
                ..Default::default()
            }]));
            self.context
                .IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            self.context.VSSetShader(&self.vertex, None);
            self.context.PSSetShader(
                if distance_only {
                    &self.distance_pixel
                } else {
                    &self.pixel
                },
                None,
            );
            self.context
                .PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            self.context
                .PSSetShaderResources(0, Some(&[Some(label.clone())]));
            self.context
                .PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            self.context.Draw(3, 0);
            self.context.PSSetShaderResources(0, Some(&[None]));
            Ok(())
        }
    }
}
