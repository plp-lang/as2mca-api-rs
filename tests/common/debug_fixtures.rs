use crate::dual_backend::Command;

pub const PIPE_TEXT: Command<'_> = Command::new(
  "PipeTextGet",
  &[("PipeName", "debug$1234567890")],
  r#"<Response><PipeText Value=""/></Response>"#,
);

pub const DEBUG_TEXT: Command<'_> = Command::new(
  "DebugTextGet",
  &[("Direction", "B")],
  r#"<Response><DebugText Value="debug output"/></Response>"#,
);
