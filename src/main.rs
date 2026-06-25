//! termchrome binary: terminal setup/teardown and the main event loop.

use std::io::{self, Stdout};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui_image::picker::Picker;

use termchrome::app::App;
use termchrome::engine;
use termchrome::engine::protocol::{EngineCommand, EngineEvent};
use termchrome::ui;

const HOME: &str = "https://example.com";

fn main() -> Result<()> {
    let arg = std::env::args().nth(1);
    if matches!(arg.as_deref(), Some("-h") | Some("--help")) {
        print_help();
        return Ok(());
    }
    let home = arg.unwrap_or_else(|| HOME.to_string());

    // Query the terminal for font size + best graphics protocol BEFORE we take
    // over the screen. Falls back to plain half-blocks if the query fails.
    let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());

    // Spin up the browser engine on its own thread.
    let (cmd_tx, cmd_rx) = mpsc::channel::<EngineCommand>();
    let (evt_tx, evt_rx) = mpsc::channel::<EngineEvent>();
    let engine_handle = thread::spawn(move || engine::run(cmd_rx, evt_tx));

    install_panic_hook();
    let mut terminal = setup_terminal()?;
    let mut app = App::new(cmd_tx.clone(), picker, &home);

    let result = run_loop(&mut terminal, &mut app, &evt_rx);

    let _ = cmd_tx.send(EngineCommand::Shutdown);
    restore_terminal(&mut terminal)?;
    let _ = engine_handle.join();

    if let Some(fatal) = app.fatal.take() {
        eprintln!("termchrome: {fatal}");
    }
    result
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
    evt_rx: &mpsc::Receiver<EngineEvent>,
) -> Result<()> {
    loop {
        while let Ok(ev) = evt_rx.try_recv() {
            app.apply_engine_event(ev);
        }

        let size = terminal.size()?;
        app.tick_layout(Rect::new(0, 0, size.width, size.height));

        terminal.draw(|f| ui::render(f, app))?;

        if app.should_quit {
            break;
        }

        if event::poll(Duration::from_millis(16))? {
            match event::read()? {
                Event::Key(k) => app.handle_key(k),
                Event::Mouse(m) => app.handle_mouse(m),
                _ => {}
            }
        }
    }
    Ok(())
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;
    Ok(())
}

/// Restore the terminal even if we panic, so the user's shell isn't left broken.
fn install_panic_hook() {
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture);
        original(info);
    }));
}

fn print_help() {
    println!("termchrome — Chrome in your terminal, pages rendered as ASCII");
    println!();
    println!("USAGE:");
    println!("    termchrome [URL]");
    println!();
    println!("KEYS:");
    println!("    Ctrl+L          focus the address bar");
    println!("    Enter           navigate / search");
    println!("    Ctrl+T          new tab          Ctrl+W     close tab");
    println!("    Ctrl+Tab        next tab         Shift+Tab  previous tab");
    println!("    Alt+Left/Right  back / forward   Ctrl+R/F5  reload");
    println!("    Arrows/PgUp/Dn  scroll           q          quit");
    println!("    Mouse: click tabs, buttons, the address bar, and links.");
}
