use std::process::Command;

use anyhow::{Context, Result, ensure};

const SINK: &str = "@DEFAULT_AUDIO_SINK@";
const QUERY: &[&str] = &["get-volume", SINK];

pub enum Change {
    Mute,
    Quieter,
    Louder,
}

impl Change {
    fn arguments(&self) -> &'static [&'static str] {
        match self {
            Self::Mute => &["set-mute", SINK, "toggle"],
            Self::Quieter => &["set-volume", "-l", "1.0", SINK, "5%-"],
            Self::Louder => &["set-volume", "-l", "1.0", SINK, "5%+"],
        }
    }

    pub fn apply(self, volume: &mut u8, muted: &mut bool) {
        if let Err(error) = self.try_apply(volume, muted, wpctl) {
            eprintln!("Touch Bar audio: {error:#}");
        }
    }

    fn try_apply(
        self,
        volume: &mut u8,
        muted: &mut bool,
        mut run: impl FnMut(&[&str]) -> Result<String>,
    ) -> Result<()> {
        let change = run(self.arguments());
        let reading = run(QUERY).and_then(|text| parse(&text));
        if let Ok(actual) = reading {
            (*volume, *muted) = actual;
        }
        change?;
        reading?;
        Ok(())
    }
}

fn wpctl(args: &[&str]) -> Result<String> {
    let output = Command::new("wpctl")
        .env("LC_ALL", "C")
        .args(args)
        .output()
        .context("could not run wpctl")?;
    ensure!(
        output.status.success(),
        "wpctl {} failed with {}",
        args[0],
        output.status
    );
    Ok(String::from_utf8(output.stdout)?)
}

pub fn read() -> Result<(u8, bool)> {
    parse(&wpctl(QUERY)?)
}

fn parse(text: &str) -> Result<(u8, bool)> {
    let mut fields = text.split_whitespace();
    ensure!(fields.next() == Some("Volume:"), "missing volume label");
    let value = fields.next().context("missing volume")?.parse::<f32>()?;
    ensure!(value.is_finite() && value >= 0.0, "invalid volume");
    let muted = match fields.next() {
        Some("[MUTED]") => true,
        None => false,
        _ => anyhow::bail!("unknown mute state"),
    };
    ensure!(fields.next().is_none(), "unexpected volume data");
    Ok(((value * 100.0).round().min(100.0) as u8, muted))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_follow_the_sink_instead_of_the_requested_step() {
        for (change, expected) in [
            (Change::Mute, "toggle"),
            (Change::Quieter, "5%-"),
            (Change::Louder, "5%+"),
        ] {
            let (mut volume, mut muted) = (70, false);
            let mut calls = Vec::new();
            change
                .try_apply(&mut volume, &mut muted, |args| {
                    calls.push(args.join(" "));
                    Ok("Volume: 0.42 [MUTED]\n".into())
                })
                .unwrap();
            assert_eq!(calls.len(), 2);
            assert!(calls[0].ends_with(expected));
            assert_eq!(calls[1], QUERY.join(" "));
            assert_eq!((volume, muted), (42, true));
        }
    }

    #[test]
    fn failed_change_is_reported_even_if_the_sink_can_be_read() {
        let (mut volume, mut muted) = (60, false);
        let result = Change::Mute.try_apply(&mut volume, &mut muted, |args| {
            ensure!(args == QUERY, "refused");
            Ok("Volume: 0.35".into())
        });
        assert_eq!(result.unwrap_err().to_string(), "refused");
        assert_eq!((volume, muted), (35, false));
    }

    #[test]
    fn unavailable_or_invalid_reading_keeps_the_last_measurement() {
        for reply in [
            "",
            "Volume: NaN",
            "1",
            "Volume: -1",
            "Volume: 0.3 unknown",
            "Volume: 0.3 [MUTED] extra",
        ] {
            let (mut volume, mut muted) = (30, true);
            assert!(
                Change::Louder
                    .try_apply(&mut volume, &mut muted, |_| Ok(reply.into()))
                    .is_err()
            );
            assert_eq!((volume, muted), (30, true));
        }
        assert_eq!(parse("Volume: 1.15").unwrap(), (100, false));
    }
}
