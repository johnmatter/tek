include!("./lib.rs");

pub fn main () -> Usually<()> {
    SamplerCli::parse().run()
}

#[derive(Debug, Parser)] #[command(version, about, long_about = None)] pub struct SamplerCli {
    /// Name of JACK client
    #[arg(short, long)] name: Option<String>,
    /// Path to plugin
    #[arg(short, long)] path: Option<String>,
}

impl SamplerCli {
    fn run (&self) -> Usually<()> {
        Tui::run(JackConnection::new("tek_sampler")?.activate_with(|jack|{
            let mut plugin = Sampler::new(
                jack,
                self.name.as_ref().map(|x|x.as_str()).unwrap_or("mixer"),
                None,
            )?;
            Ok(plugin)
        })?)?;
        Ok(())
    }
}
