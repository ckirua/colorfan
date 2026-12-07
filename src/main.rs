use std::io::{self, stdout};
use std::time::Duration;

use anyhow::{Context, Result};
use crossterm::event::{self, Event};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use colorfan::app::App;
use colorfan::config::Config;
use colorfan::openrgb;
use colorfan::server::OpenRgbServer;
use colorfan::ui;

fn main() {
    if let Err(e) = run() {
        eprintln!("colorfan error: {e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next()) {
        (None, None) => {}
        (Some(arg), None) if arg == "--off" => return turn_off(),
        (Some(arg), None) if arg == "--help" || arg == "-h" => {
            println!(
                "Usage: colorfan [--off | --version]\n\nWithout arguments, open the TUI.\n  --off      Set every zone on the configured device to black, save, and exit.\n  --version  Print the version and exit."
            );
            return Ok(());
        }
        (Some(arg), None) if arg == "--version" || arg == "-V" => {
            println!("colorfan {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        _ => anyhow::bail!("usage: colorfan [--off | --version]"),
    }

    let config = Config::load().context("loading config")?;

    let _sdk_server = if config.prefer_sdk {
        match OpenRgbServer::ensure(&config) {
            Ok(s) => {
                if s.owned() {
                    eprintln!("colorfan: OpenRGB SDK server ready (started by colorfan)");
                } else {
                    eprintln!("colorfan: using existing OpenRGB SDK server on :6742");
                }
                Some(s)
            }
            Err(e) => {
                eprintln!(
                    "colorfan: SDK server unavailable ({e:#}); applies will use CLI (~7–8s each)"
                );
                None
            }
        }
    } else {
        None
    };

    eprintln!("colorfan: probing OpenRGB devices…");
    let devices = match openrgb::list_devices(&config) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("warning: could not list devices ({e:#}); using fallback zones");
            openrgb::parse_devices("")
        }
    };

    let mut app = App::new(config, devices);

    let mut terminal = setup_terminal()?;
    let result = event_loop(&mut terminal, &mut app);
    restore_terminal(&mut terminal)?;
    result
}

fn turn_off() -> Result<()> {
    let mut config = Config::load().context("loading config")?;
    let devices = openrgb::list_devices(&config)?;
    let device = devices
        .iter()
        .find(|device| device.index == config.device)
        .context("configured OpenRGB device not found")?;
    anyhow::ensure!(!device.zones.is_empty(), "configured device has no zones");
    let zones: Vec<(u32, &str)> = (0..device.zones.len() as u32)
        .map(|zone| (zone, "000000"))
        .collect();
    let result = openrgb::apply_zones(&config, config.device, &zones)?;
    anyhow::ensure!(result.success, "turning LEDs off failed: {}", result.output);
    config.zone_colors = zones
        .into_iter()
        .map(|(zone, color)| (zone, color.to_owned()))
        .collect();
    config.save().context("saving off colors")?;
    println!(
        "colorfan: device {} LEDs off ({})",
        config.device, result.backend
    );
    Ok(())
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>> {
    enable_raw_mode().context("enable raw mode")?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen).context("enter alternate screen")?;
    let backend = CrosstermBackend::new(out);
    Terminal::new(backend).context("create terminal")
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    disable_raw_mode().ok();
    execute!(terminal.backend_mut(), LeaveAlternateScreen).ok();
    terminal.show_cursor().ok();
    Ok(())
}

fn event_loop(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> Result<()> {
    loop {
        let _ = app.poll_jobs();
        terminal.draw(|f| ui::draw(f, app))?;

        let wait = if app.busy {
            Duration::from_millis(80)
        } else {
            Duration::from_millis(200)
        };

        if !event::poll(wait)? {
            continue;
        }
        if let Event::Key(key) = event::read()? {
            if key.kind != crossterm::event::KeyEventKind::Press {
                continue;
            }
            app.handle_key(key)?;
            if app.should_quit {
                break;
            }
        }
    }
    Ok(())
}
