use anyhow::{Context as _, Result};

pub(crate) struct Config {
    pub(crate) port: u16,
}

impl Config {
    pub(crate) fn read() -> Result<Self> {
        let port = std::env::var("MYIP_PORT")
            .context("failed to read env var MYIP_PORT")?
            .parse()
            .context("failed to parse env var MYIP_PORT")?;

        Ok(Self { port })
    }
}
