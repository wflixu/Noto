///|
pub fn program_with_environment(
  environment : @services.AppEnvironment,
) -> @moui.Program[Model, Msg] {
  @moui.Program::new_with_environment(
    init=fn() { (Model::new(), @moui.Effect::none()) },
    update=fn(model, msg) {
      (update(model, msg, environment), @moui.Effect::none())
    },
    view=fn(model, runtime_environment) { view(model, runtime_environment) },
  )
}

///|
pub fn program() -> @moui.Program[Model, Msg] {
  program_with_environment(@services.AppEnvironment::new())
}
