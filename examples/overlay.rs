use crossterm::event::{self, Event, KeyCode};
use ratatui::DefaultTerminal;
use ratatui_shader::presets::{PLASMA, RAYMARCH, WAVE};
use ratatui_shader::{ShaderCanvas, ShaderError, ShaderState};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // start with the sphere because i need something pretty to flex in the gif
    let mut shader = ShaderState::new(RAYMARCH)?;
    ratatui::run(|term| app(term, &mut shader))?;
    Ok(())
}

fn app(term: &mut DefaultTerminal, shader: &mut ShaderState) -> Result<(), ShaderError> {
    let start = Instant::now();
    let mut last = start;

    loop {
        let now = Instant::now();
        let elapsed = (now - start).as_secs_f32();
        let dt = (now - last).as_secs_f32();
        last = now;

        shader.update(elapsed, dt);

        term.draw(|frame| {
            frame.render_stateful_widget(ShaderCanvas::new(), frame.area(), shader);
        })
        .ok();

        if event::poll(Duration::from_millis(16)).unwrap_or(false)
            && let Ok(Event::Key(key)) = event::read()
        {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                // hot-swapping the shader is the whole party trick, no restart required
                KeyCode::Char('1') => shader.reload(PLASMA)?,
                KeyCode::Char('2') => shader.reload(RAYMARCH)?,
                KeyCode::Char('3') => shader.reload(WAVE)?,
                _ => {}
            }
        }
    }

    Ok(())
}
