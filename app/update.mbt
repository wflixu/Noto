///|
pub fn update(
  _model : Model,
  msg : Msg,
  _environment : @services.AppEnvironment,
) -> Model {
  match msg {
    SelectPage(page) => { page, }
  }
}
