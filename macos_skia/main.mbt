///|
fn main {
  let window_drag = @app.window_drag_source()
  let environment = @platform_host.app_environment(
    window_drag=Some(window_drag),
  )
  let runtime = @runtime.new_program_with_dimensions(
    program=@app.program_with_environment(environment),
    width=1280.0,
    height=800.0,
  )
  @apphost.run_app("Noto", runtime)
  .render_all(
    @render_skia.from_env(platform=@render_skia.NativeGpuPlatform::MacOS),
  )
  .backend(
    @platform_host.entry(
      options=@platform_host.MacosHostAppOptions::new(
        transparent_titlebar=true,
        window_drag=Some(window_drag),
      ),
    ),
  )
  .run()
}
