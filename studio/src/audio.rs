#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    None,
    File,
    Demo,
    Mic,
    System,
}

#[derive(Clone, Copy, Debug)]
pub enum Command {
    Open,
    Demo,
    Mic,
    System,
    Stop,
    Toggle,
    Seek(f32),
    Volume(f32),
}

#[derive(Clone, Debug)]
pub struct Status {
    pub source: Source,
    pub name: String,
    pub playing: bool,
    pub position: f32,
    pub duration: f32,
    pub rate: f32,
    pub error: Option<String>,
}

impl Default for Status {
    fn default() -> Self {
        Self {
            source: Source::None,
            name: String::new(),
            playing: false,
            position: 0.0,
            duration: 0.0,
            rate: 48000.0,
            error: None,
        }
    }
}
