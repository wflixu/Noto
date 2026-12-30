///|
fn main {
  let environment = @platform_host.app_environment()
  let runtime = @runtime.new_program_with_dimensions(
    program=@app.program_with_environment(environment),
    width=1280.0,
    height=800.0,
  )
  @apphost.run_app("Noto", runtime)
  .render_all(
    @render_skia.from_env(platform=@render_skia.NativeGpuPlatform::MacOS),
  )
  .backend(@platform_host.entry())
  .run()
}
