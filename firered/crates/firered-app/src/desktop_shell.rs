//! Native host: fixed GBA buffer, shared Rust UI and framebuffer-space pointers.
use dotzuki_app::GameWindowConfig;
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::{input::BufferedInput, window::GameLoop, FbSurface};
use pixels::{PixelsBuilder, SurfaceTexture};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    dpi::LogicalSize,
    event::{ElementState, Event, MouseButton, TouchPhase, WindowEvent},
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::Window,
};

pub fn run(
    config: GameWindowConfig,
    mut game: crate::boot::Root,
) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let size = LogicalSize::new(
        (config.width * config.scale) as f64,
        (config.height * config.scale) as f64,
    );
    #[allow(deprecated)]
    let window = Arc::new(
        event_loop.create_window(
            Window::default_attributes()
                .with_title(&config.title)
                .with_inner_size(size)
                .with_min_inner_size(LogicalSize::new(config.width as f64, config.height as f64))
                .with_resizable(config.resizable),
        )?,
    );
    let size = window.inner_size();
    let mut pixels = PixelsBuilder::new(
        config.width,
        config.height,
        SurfaceTexture::new(size.width, size.height, window.clone()),
    )
    .build()?;
    let mut fb = FrameBuffer::new_screen(config.width, config.height);
    let mut input = BufferedInput::default();
    let mut cursor = (0.0, 0.0);
    let mut next = Instant::now();
    let step = Duration::from_nanos(16_742_706);
    #[allow(deprecated)]
    event_loop.run(move |event, elwt| match event {
        Event::WindowEvent { event, .. } => match event {
            WindowEvent::CloseRequested => elwt.exit(),
            WindowEvent::Focused(false) => {
                input.clear();
                game.pointer(3, 0, 0.0, 0.0);
            }
            WindowEvent::CursorMoved { position, .. } => {
                cursor = (position.x as f32, position.y as f32);
                let (x, y) = pixels
                    .window_pos_to_pixel(cursor)
                    .map(|(x, y)| (x as isize, y as isize))
                    .unwrap_or_else(|p| p);
                game.pointer(1, u64::MAX, x as f32, y as f32);
                window.request_redraw();
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                let (x, y) = pixels
                    .window_pos_to_pixel(cursor)
                    .map(|(x, y)| (x as isize, y as isize))
                    .unwrap_or_else(|p| p);
                game.pointer(
                    if state == ElementState::Pressed { 0 } else { 2 },
                    u64::MAX,
                    x as f32,
                    y as f32,
                );
                window.request_redraw();
            }
            WindowEvent::Touch(t) => {
                let (x, y) = pixels
                    .window_pos_to_pixel((t.location.x as f32, t.location.y as f32))
                    .map(|(x, y)| (x as isize, y as isize))
                    .unwrap_or_else(|p| p);
                let phase = match t.phase {
                    TouchPhase::Started => 0,
                    TouchPhase::Moved => 1,
                    TouchPhase::Ended => 2,
                    TouchPhase::Cancelled => 3,
                };
                game.pointer(phase, t.id, x as f32, y as f32);
                window.request_redraw();
            }
            WindowEvent::KeyboardInput { event: key, .. } => {
                if let PhysicalKey::Code(code) = key.physical_key {
                    if code == KeyCode::Escape && key.state == ElementState::Pressed {
                        elwt.exit();
                    }
                    input.set_from_keycode(code, key.state == ElementState::Pressed);
                }
            }
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                game.pointer(3, 0, 0.0, 0.0);
                if let Err(e) = pixels.resize_surface(size.width, size.height) {
                    log::error!("Resize failed: {e}");
                    elwt.exit();
                }
            }
            WindowEvent::RedrawRequested => {
                game.draw(&mut fb);
                fb.present_into(pixels.frame_mut());
                if let Err(e) = pixels.render() {
                    log::error!("Render failed: {e}");
                    elwt.exit();
                }
            }
            _ => {}
        },
        Event::AboutToWait => {
            let now = Instant::now();
            if now >= next {
                game.update(&input.next_frame());
                window.request_redraw();
                next += step;
                if next < now {
                    next = now + step;
                }
            }
            elwt.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(next));
        }
        _ => {}
    })?;
    Ok(())
}
