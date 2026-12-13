use crossterm::event::{self, Event, KeyCode};
use ratatui::DefaultTerminal;
use ratatui_shader::presets::PLASMA;
use ratatui_shader::{ShaderCanvas, ShaderState};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // init the gpu and compile the shader before taking over the terminal screen
    let mut shader = ShaderState::new(PLASMA)?;
    ratatui::run(|term| app(term, &mut shader))?;
    Ok(())
}

// here we go, the app loop!!! ლ(╹◡╹ლ)
fn app(
    term: &mut DefaultTerminal,
    shader: &mut ShaderState,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let mut last = start;

    loop {
        let now = Instant::now();
        let elapsed = (now - start).as_secs_f32();
        let dt = (now - last).as_secs_f32();
        last = now;

        shader.update(elapsed, dt);

        // draw errors used to get .ok()'d into the void, now they actually say something
        term.draw(|frame| {
            frame.render_stateful_widget(ShaderCanvas::new(), frame.area(), shader);
        })?;

        // ~60 fps cap so we dont melt the terminal emulator's ansi parser
        if event::poll(Duration::from_millis(16))?
            && let Event::Key(key) = event::read()?
            && matches!(key.code, KeyCode::Char('q') | KeyCode::Esc)
        {
            break;
        }
    }

    Ok(())
}
