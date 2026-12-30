///|
fn print_version(json : Bool) -> Unit {
  if json {
    println(
      "{\"protocol\":1,\"ok\":true,\"data\":{\"name\":\"noto\",\"version\":\"0.1.0\"}}",
    )
  } else {
    println("noto 0.1.0")
  }
}

///|
fn print_help() -> Unit {
  println("noto — Agent CLI for local Markdown knowledge bases")
  println("")
  println("Usage:")
  println("  noto --version [--json]")
  println("  noto --help")
  println("")
  println("The vault commands are not implemented in this scaffold yet.")
}

///|
fn main {
  let raw_args = @env.args()
  let args = if raw_args.is_empty() { [] } else { raw_args[1:].to_owned() }
  let json = args.contains("--json")
  let mut command = "--help"
  for arg in args {
    if arg != "--json" {
      command = arg
    }
  }
  match command {
    "--version" => print_version(json)
    "--help" | "-h" => print_help()
    _ => {
      println("noto: unknown command: \{command}")
      println("Run `noto --help` for usage.")
      @sys.exit(2)
    }
  }
}
