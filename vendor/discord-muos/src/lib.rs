pub mod activity {
    #[derive(Clone, Copy, Debug)]
    pub enum ActivityType { Playing, Listening, Watching, Competing }
    #[derive(Clone, Copy, Debug)]
    pub enum StatusDisplayType { Name, State, Details }
    #[derive(Default)]
    pub struct Assets<'a> { _p: std::marker::PhantomData<&'a ()> }
    impl<'a> Assets<'a> {
        pub fn new() -> Self { Self::default() }
        pub fn large_image(self, _: impl AsRef<str>) -> Self { self }
        pub fn large_url(self, _: impl AsRef<str>) -> Self { self }
        pub fn large_text(self, _: impl AsRef<str>) -> Self { self }
        pub fn small_image(self, _: impl AsRef<str>) -> Self { self }
        pub fn small_text(self, _: impl AsRef<str>) -> Self { self }
    }
    #[derive(Default)]
    pub struct Timestamps;
    impl Timestamps {
        pub fn new() -> Self { Self }
        pub fn start(self, _: i64) -> Self { self }
        pub fn end(self, _: i64) -> Self { self }
    }
    pub struct Button<'a> { _p: std::marker::PhantomData<&'a ()> }
    impl<'a> Button<'a> {
        pub fn new(_: impl AsRef<str>, _: impl AsRef<str>) -> Self { Self { _p: std::marker::PhantomData } }
    }
    #[derive(Default)]
    pub struct Activity<'a> { _p: std::marker::PhantomData<&'a ()> }
    impl<'a> Activity<'a> {
        pub fn new() -> Self { Self::default() }
        pub fn name(self, _: impl AsRef<str>) -> Self { self }
        pub fn details(self, _: impl AsRef<str>) -> Self { self }
        pub fn state(self, _: impl AsRef<str>) -> Self { self }
        pub fn assets(self, _: Assets<'a>) -> Self { self }
        pub fn timestamps(self, _: Timestamps) -> Self { self }
        pub fn buttons(self, _: Vec<Button<'a>>) -> Self { self }
        pub fn activity_type(self, _: ActivityType) -> Self { self }
        pub fn status_display_type(self, _: StatusDisplayType) -> Self { self }
        pub fn state_url(self, _: impl AsRef<str>) -> Self { self }
        pub fn details_url(self, _: impl AsRef<str>) -> Self { self }
    }
}

pub trait DiscordIpc {
    fn connect(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    fn close(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    fn set_activity(&mut self, payload: activity::Activity) -> Result<(), Box<dyn std::error::Error>>;
    fn clear_activity(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    fn reconnect(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    fn recv(&mut self) -> Result<(u32, serde_json::Value), Box<dyn std::error::Error>> { Err("disabled".into()) }
}

pub struct DiscordIpcClient;
impl DiscordIpcClient {
    pub fn new(_: &str) -> Self { Self }
}
impl DiscordIpc for DiscordIpcClient {
    fn connect(&mut self) -> Result<(), Box<dyn std::error::Error>> { Err("disabled".into()) }
    fn close(&mut self) -> Result<(), Box<dyn std::error::Error>> { Ok(()) }
    fn set_activity(&mut self, _: activity::Activity) -> Result<(), Box<dyn std::error::Error>> { Ok(()) }
    fn clear_activity(&mut self) -> Result<(), Box<dyn std::error::Error>> { Ok(()) }
    fn reconnect(&mut self) -> Result<(), Box<dyn std::error::Error>> { Err("disabled".into()) }
}
