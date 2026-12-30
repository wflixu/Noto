///|
test "default page is notes" {
  inspect(@app.Model::new().current_page().id(), content="notes")
}

///|
test "select page updates model" {
  let environment = @services.AppEnvironment::new()
  let model = @app.update(
    @app.Model::new(),
    @app.SelectPage(@app.Daily),
    environment,
  )
  inspect(model.current_page().id(), content="daily")
}
