//! TEST ONLY: bounded-strip field compute timing, not a production GPU renderer.
//! No HWND, compositor presentation, input region, labels, hooks, polling or desktop capture.
use std::{mem::size_of, time::Instant};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D::{Fxc::*, *},
            Direct3D11::*,
            Dxgi::{Common::*, *},
        },
    },
    core::*,
};

const SHADER: &str = r#"
cbuffer Parameters : register(b0) {
 float4 screen; uint4 strip; uint4 counts;
 float4 borders[4]; float4 windows[3]; float4 sections[3];
};
RWTexture2D<float4> pixels : register(u0);
float sd(float2 p,float4 b,float r) {
 float2 q=abs(p-b.xy)-b.zw+r;
 return length(max(q,0))+min(max(q.x,q.y),0)-r;
}
float smin(float a,float b,float k) {
 if(k<=0)return min(a,b);
 float h=max(k-abs(a-b),0)/k;
 return min(a,b)-h*h*k/4;
}
float field(float2 p) {
 float db=1e9;
 [unroll] for(uint i=0;i<4;i++) db=smin(db,sd(p,borders[i],14),28);
 [unroll] for(uint j=0;j<3;j++) db=-smin(-db,sd(p,windows[j],18),12);
 float fil=smin(db,min(min(p.x,p.y),min(screen.x-p.x,screen.y-p.y)),20);
 float dm=db;
 [unroll] for(uint s=0;s<3;s++) dm=smin(dm,sd(p,sections[s],20),40);
 return min(fil,dm);
}
[numthreads(8,8,1)] void main(uint3 tid:SV_DispatchThreadID) {
 if(tid.x>=strip.z || tid.y>=strip.w)return;
 if(counts.w==0){pixels[tid.xy]=float4(0,0,0,0);return;}
 if(counts.z==1){float a=saturate(0.5-field(float2(strip.xy+tid.xy)+0.5));pixels[tid.xy]=float4(float3(24,37,45)/255*a,a);return;}
 float a=0;
 [unroll]for(uint sy=0;sy<2;sy++)[unroll]for(uint sx=0;sx<2;sx++) {
  float2 p=float2(strip.xy+tid.xy)+(float2(sx,sy)+0.5)/2;
  a+=field(p)<0?0.25:0;
 }
 pixels[tid.xy]=float4(float3(24,37,45)/255*a,a);
}
"#;

#[repr(C)]
struct Parameters {
    screen: [f32; 4],
    strip: [u32; 4],
    counts: [u32; 4],
    borders: [[f32; 4]; 4],
    windows: [[f32; 4]; 3],
    sections: [[f32; 4]; 3],
}
fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> [f32; 4] {
    [
        (x0 + x1) / 2.,
        (y0 + y1) / 2.,
        (x1 - x0) / 2.,
        (y1 - y0) / 2.,
    ]
}
fn params(strip: [u32; 4], enabled: bool, analytic: bool, step: usize) -> Parameters {
    // Three fixed real-size window inputs; none covers a screen edge, so the
    // production straight-edge guard has zero weight in this diagnostic subset.
    let amount = (step % 60) as f32 / 59.;
    let depths = [150. - 64. * amount, 130. - 54. * amount, 90. - 44. * amount];
    Parameters {
        screen: [1600., 900., 0., 0.],
        strip,
        counts: [4, 3, u32::from(analytic), u32::from(enabled)],
        borders: [
            rect(0., -60., 1600., 26.),
            rect(1574., 0., 1660., 900.),
            rect(0., 874., 1600., 960.),
            rect(-60., 0., 26., 900.),
        ],
        windows: [
            rect(500. - 14., 120. - 14., 1100. + 14., 700. + 14.),
            rect(1400. - 14., 300. - 14., 1560. + 14., 700. + 14.),
            rect(400. - 14., 780. - 14., 1000. + 14., 870. + 14.),
        ],
        sections: [
            rect(400., -40., 1000., depths[0]),
            rect(1600. - depths[1], 200., 1640., 600.),
            rect(250., 900. - depths[2], 800., 940.),
        ],
    }
}
struct Band {
    rect: [u32; 4],
    texture: ID3D11Texture2D,
    uav: ID3D11UnorderedAccessView,
}
unsafe fn query(device: &ID3D11Device, kind: D3D11_QUERY) -> Result<ID3D11Query> {
    let mut q = None;
    unsafe {
        device.CreateQuery(
            &D3D11_QUERY_DESC {
                Query: kind,
                MiscFlags: 0,
            },
            Some(&mut q),
        )?;
    }
    q.ok_or_else(|| Error::new(E_FAIL, "query missing"))
}
unsafe fn data<T: Default>(context: &ID3D11DeviceContext, query: &ID3D11Query) -> Result<T> {
    let mut value = T::default();
    // Map of a subsequent staging copy is the blocking completion fence.
    // No sleep/timer/polling loop and no GetData retry/certification machinery.
    unsafe {
        context.GetData(
            query,
            Some(&mut value as *mut T as *mut _),
            size_of::<T>() as u32,
            0,
        )?;
    }
    Ok(value)
}
fn percentile(values: &mut [f64], p: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    values[((values.len() as f64 * p).ceil() as usize)
        .saturating_sub(1)
        .min(values.len() - 1)]
}
fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    if !std::env::args().any(|a| a == "--owner-cpu-gate-failed") {
        return Err("Diagnostic not run: requires root confirmation CPU gate failed".into());
    }
    unsafe {
        let mut device = None;
        let mut context = None;
        let mut level = D3D_FEATURE_LEVEL::default();
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            Some(&mut level),
            Some(&mut context),
        )?;
        let device = device.ok_or("device absent")?;
        let context = context.ok_or("context absent")?;
        let dxgi: IDXGIDevice = device.cast()?;
        let adapter = dxgi.GetAdapter()?.GetDesc()?;
        let name = String::from_utf16_lossy(
            &adapter.Description[..adapter
                .Description
                .iter()
                .position(|v| *v == 0)
                .unwrap_or(adapter.Description.len())],
        );
        println!(
            "TEST_ONLY gpu={name:?} feature_level={level:?} viewport=1600x900 bounded_strips=true AA=2x2 subset_no_labels_input_regions_swapchains_or_presents=true"
        );
        let mut code = None;
        let mut errors = None;
        if let Err(e) = D3DCompile(
            SHADER.as_ptr().cast(),
            SHADER.len(),
            s!("b3-gpu-feasibility"),
            None,
            None,
            s!("main"),
            s!("cs_5_0"),
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut code,
            Some(&mut errors),
        ) {
            if let Some(errors) = errors {
                eprintln!(
                    "{}",
                    String::from_utf8_lossy(std::slice::from_raw_parts(
                        errors.GetBufferPointer().cast::<u8>(),
                        errors.GetBufferSize()
                    ))
                );
            }
            return Err(e.into());
        }
        let code = code.ok_or("compiled code absent")?;
        let bytes =
            std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize());
        let mut shader = None;
        device.CreateComputeShader(bytes, None, Some(&mut shader))?;
        let shader = shader.ok_or("shader absent")?;
        let mut buffer = None;
        device.CreateBuffer(
            &D3D11_BUFFER_DESC {
                ByteWidth: size_of::<Parameters>() as u32,
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                ..Default::default()
            },
            None,
            Some(&mut buffer),
        )?;
        let buffer = buffer.ok_or("buffer absent")?;
        let rects = [
            [0, 0, 1600, 200],
            [0, 760, 1600, 140],
            [0, 200, 60, 560],
            [1420, 200, 180, 560],
        ];
        let mut bands = Vec::new();
        for rect in rects {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: rect[2],
                Height: rect[3],
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_UNORDERED_ACCESS.0 as u32,
                ..Default::default()
            };
            let mut texture = None;
            device.CreateTexture2D(&desc, None, Some(&mut texture))?;
            let texture = texture.ok_or("texture absent")?;
            let mut uav = None;
            device.CreateUnorderedAccessView(&texture, None, Some(&mut uav))?;
            bands.push(Band {
                rect,
                texture,
                uav: uav.ok_or("UAV absent")?,
            });
        }
        let mut stage_desc = D3D11_TEXTURE2D_DESC::default();
        bands[0].texture.GetDesc(&mut stage_desc);
        stage_desc.Usage = D3D11_USAGE_STAGING;
        stage_desc.BindFlags = 0;
        stage_desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let mut staging = None;
        device.CreateTexture2D(&stage_desc, None, Some(&mut staging))?;
        let staging = staging.ok_or("staging absent")?;
        let disjoint = query(&device, D3D11_QUERY_TIMESTAMP_DISJOINT)?;
        let start = query(&device, D3D11_QUERY_TIMESTAMP)?;
        let end = query(&device, D3D11_QUERY_TIMESTAMP)?;
        context.CSSetShader(&shader, None);
        context.CSSetConstantBuffers(0, Some(&[Some(buffer.clone())]));
        let tex_bytes: u64 = bands
            .iter()
            .map(|b| u64::from(b.rect[2]) * u64::from(b.rect[3]) * 4)
            .sum();
        println!(
            "output_texture_bytes={tex_bytes} staging_bytes={} constant_bytes={} warmup=5 measured=60 positive_control=clear_shader GPU_timestamps_exclude_readback=true CPU_wall_includes_readback=true",
            stage_desc.Width as u64 * stage_desc.Height as u64 * 4,
            size_of::<Parameters>()
        );
        for (enabled, analytic) in [(false, false), (true, false), (true, true)] {
            let mut gpu = Vec::new();
            let mut cpu = Vec::new();
            let mut final_nonzero = 0;
            let mut final_checksum = 0u64;
            for iteration in 0..65 {
                let wall = Instant::now();
                context.Begin(&disjoint);
                context.End(&start);
                for b in &bands {
                    let p = params(b.rect, enabled, analytic, iteration);
                    context.UpdateSubresource(&buffer, 0, None, &p as *const _ as *const _, 0, 0);
                    context.CSSetUnorderedAccessViews(
                        0,
                        1,
                        Some([Some(b.uav.clone())].as_ptr()),
                        None,
                    );
                    context.Dispatch(b.rect[2].div_ceil(8), b.rect[3].div_ceil(8), 1);
                }
                context.CSSetUnorderedAccessViews(0, 1, Some([None].as_ptr()), None);
                context.End(&end);
                context.End(&disjoint);
                context.CopyResource(&staging, &bands[0].texture);
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
                if iteration == 64 {
                    for y in 0..stage_desc.Height {
                        let row = std::slice::from_raw_parts(
                            mapped
                                .pData
                                .cast::<u8>()
                                .add(y as usize * mapped.RowPitch as usize),
                            stage_desc.Width as usize * 4,
                        );
                        for pixel in row.chunks_exact(4) {
                            final_checksum = final_checksum.wrapping_add(pixel[3] as u64);
                            final_nonzero += usize::from(pixel[3] > 0);
                        }
                    }
                }
                context.Unmap(&staging, 0);
                let timing: D3D11_QUERY_DATA_TIMESTAMP_DISJOINT = data(&context, &disjoint)?;
                let a: u64 = data(&context, &start)?;
                let b: u64 = data(&context, &end)?;
                if timing.Disjoint.as_bool() || timing.Frequency == 0 || b <= a {
                    return Err(
                        "invalid/disjoint GPU timestamps after staging fence; no polling fallback"
                            .into(),
                    );
                }
                if iteration >= 5 {
                    gpu.push((b - a) as f64 * 1000. / timing.Frequency as f64);
                    cpu.push(wall.elapsed().as_secs_f64() * 1000.);
                }
            }
            if enabled {
                assert!(
                    final_nonzero > 10000 && final_nonzero < 320000,
                    "positive readback must contain paint and opening"
                );
            } else {
                assert_eq!(final_checksum, 0, "clear control failed");
            }
            let raw_gpu = gpu.clone();
            let raw_cpu = cpu.clone();
            println!(
                "enabled={enabled} analytic_one_distance_sample={analytic} GPU_ms_median={:.6} GPU_ms_p99={:.6} CPU_submit_and_top_strip_readback_ms_median={:.6} CPU_submit_and_top_strip_readback_ms_p99={:.6} top_strip_nonzero_alpha={final_nonzero} top_strip_alpha_checksum={final_checksum} raw_GPU_ms={raw_gpu:?} raw_CPU_ms={raw_cpu:?}",
                percentile(&mut gpu, 0.5),
                percentile(&mut gpu, 0.99),
                percentile(&mut cpu, 0.5),
                percentile(&mut cpu, 0.99)
            );
        }
        println!(
            "LIMITS: diagnostic f32 kernel only; no D2D/DirectWrite/composition/swapchain/input mask/readback-to-region integration. No original-reference field parity, shared-input feasibility, visual PASS, final B3 PASS, or production GPU adoption is established. F32/2x2coverage and single-distance analytic clamp(.5-d,0,1) differ from production f64 contour/D2D resolve. Analytic width assumes gradient approximately1; blended field is NOT an exact SDF. Cost is not an end-to-end frame time. No full-monitor GPU texture allocated."
        );
    }
    Ok(())
}
