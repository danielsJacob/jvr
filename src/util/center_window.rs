use slint::winit_030::{EventResult, WinitWindowAccessor, winit};

pub fn center_window(window: &slint::Window) {
    let mut centered = false;
    window.on_winit_window_event(move |window, _event| {
        if !centered {
            centered = true;
            if window
                .with_winit_window(|window| {
                    if let Some(monitor) = window.current_monitor() {
                        let window_size = window.outer_size();
                        let monitor_size = monitor.size();
                        let monitor_position = monitor.position();
                        let position = winit::dpi::PhysicalPosition {
                            x: (monitor_position.x as f32 + monitor_size.width as f32 * 0.5
                                - window_size.width as f32 * 0.5)
                                as i32,
                            y: (monitor_position.y as f32 + monitor_size.height as f32 * 0.5
                                - window_size.height as f32 * 0.5)
                                as i32,
                        };
                        window.set_outer_position(position);
                    } else {
                        eprintln!("Could not center window: no current monitor was detected.");
                    }
                })
                .is_none()
            {
                eprintln!("Could not center window: the native window is not available.");
            }
        }
        EventResult::Propagate
    });
}
