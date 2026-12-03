use awl_render::Renderer;

#[test]
#[ignore = "requires native D3D11; isolated environment-variable fallback injection"]
fn unavailable_shader_feature_selects_cpu_renderer() {
    // This ignored test runs alone in the documented native evidence command.
    unsafe { std::env::set_var("AWL_TEST_SHADER_UNAVAILABLE", "1") };
    let renderer = Renderer::new().expect("CPU renderer creation");
    unsafe { std::env::remove_var("AWL_TEST_SHADER_UNAVAILABLE") };
    assert!(!renderer.gpu_active());
    assert_eq!(
        renderer.gpu_failure(),
        Some("injected unavailable shader feature")
    );
}
