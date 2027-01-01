///|
fn with_status(model : Model, status : String) -> Model {
  { ..model, status, }
}

///|
fn parent_directory(path : String) -> String? {
  let chars = path.to_array()
  let mut last = -1
  for index in 0..<chars.length() {
    if chars[index] == '/' {
      last = index
    }
  }
  if last < 0 {
    None
  } else if last == 0 {
    Some("/")
  } else {
    Some(String::from_array(chars[:last]))
  }
}

///|
fn load_document(_model : Model, path : String, text : String) -> Model {
  {
    session: @editor.new_session(text),
    selection: @editor.select(0, None),
    document_path: Some(path),
    saved_source: text,
    base_dir: parent_directory(path),
    status: "已打开",
  }
}

///|
fn mark_document_saved(model : Model, path : String, text : String) -> Model {
  {
    ..model,
    document_path: Some(path),
    saved_source: text,
    base_dir: parent_directory(path),
    status: "已保存",
  }
}

///|
fn file_dialog_error(prefix : String, error : @services.ServiceError) -> String {
  prefix + "：" + error.message
}

///|
fn open_dialog_effect(services : @services.AppServices) -> @moui.Effect[Msg] {
  services
  .files()
  .open_file(
    options=@services.FileDialogOptions::new(title="打开 Markdown", filters=[
      "md", "markdown",
    ]),
  )
  .effect(map=result => OpenDialogResult(result))
}

///|
fn save_dialog_effect(services : @services.AppServices) -> @moui.Effect[Msg] {
  services
  .files()
  .save_file(
    options=@services.FileDialogOptions::new(
      title="保存 Markdown",
      filters=["md", "markdown"],
      default_name=Some("未命名.md"),
    ),
  )
  .effect(map=result => SaveDialogResult(result))
}

///|
fn start_write(
  model : Model,
  path : String,
  services : @services.AppServices,
) -> (Model, @moui.Effect[Msg]) {
  let text = @editor.source(model.session)
  (
    with_status(model, "正在保存…"),
    services
    .files()
    .write_text(path, text)
    .effect(map=result => FileWritten(path, text, result)),
  )
}

///|
pub fn update_with_services(
  model : Model,
  msg : Msg,
  services : @services.AppServices,
) -> (Model, @moui.Effect[Msg]) {
  match msg {
    OpenFile =>
      if model.dirty() {
        (
          with_status(model, "有未保存的修改，请先保存"),
          @moui.Effect::none(),
        )
      } else {
        (
          with_status(model, "正在选择文件…"),
          open_dialog_effect(services),
        )
      }
    OpenDialogResult(result) =>
      match result {
        @services.Success(path) => {
          let effect = services
            .files()
            .read_text(path)
            .effect(map=result => FileRead(path, result))
          (with_status(model, "正在读取…"), effect)
        }
        @services.Failure(error) =>
          (
            with_status(model, file_dialog_error("无法选择文件", error)),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消打开"), @moui.Effect::none())
      }
    FileRead(path, result) =>
      match result {
        @services.Success(text) =>
          (load_document(model, path, text), @moui.Effect::none())
        @services.Failure(error) =>
          (
            with_status(model, file_dialog_error("无法读取文件", error)),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消读取"), @moui.Effect::none())
      }
    SaveFile =>
      match model.document_path {
        Some(path) => start_write(model, path, services)
        None =>
          (
            with_status(model, "正在选择保存位置…"),
            save_dialog_effect(services),
          )
      }
    SaveDialogResult(result) =>
      match result {
        @services.Success(path) => start_write(model, path, services)
        @services.Failure(error) =>
          (
            with_status(
              model,
              file_dialog_error("无法选择保存位置", error),
            ),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消保存"), @moui.Effect::none())
      }
    FileWritten(path, text, result) =>
      match result {
        @services.Success(_) =>
          (mark_document_saved(model, path, text), @moui.Effect::none())
        @services.Failure(error) =>
          (
            with_status(model, file_dialog_error("保存失败", error)),
            @moui.Effect::none(),
          )
        @services.Cancelled =>
          (with_status(model, "已取消保存"), @moui.Effect::none())
      }
    _ => (update(model, msg), @moui.Effect::none())
  }
}
