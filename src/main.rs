#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Result;
use slint::{ComponentHandle, Model, ModelRc, PhysicalPosition, VecModel};
use std::rc::Rc;

mod util;
use util::center_window::center_window;

slint::include_modules!();

const GRID_SIZE: f32 = 40.0;
const CAMERA_WIDTH: f32 = 320.0;
const CAMERA_HEIGHT: f32 = 80.0;

fn main() -> Result<()> {
    // this needs refactoring for dashboard launch but yolo waste code!
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .select()?;

    let app = AppWindow::new()?;
    let welcome = StartWindow::new()?;
    let dialog = AddCameraWindow::new()?;
    let feeds = Rc::new(VecModel::<CameraFeed>::default());
    app.set_feeds(ModelRc::from(Rc::clone(&feeds)));

    {
        let app_weak = app.as_weak();
        let welcome_weak = welcome.as_weak();
        welcome.on_new_workspace(move || {
            if let Some(app) = app_weak.upgrade()
                && let Err(error) = app.show()
            {
                eprintln!("Could not open workspace: {error}");
                return;
            }

            if let Some(welcome) = welcome_weak.upgrade()
                && let Err(error) = welcome.hide()
            {
                eprintln!("Could not close welcome screen: {error}");
            }
        });
    }

    {
        let dialog_weak = dialog.as_weak();
        let app_weak = app.as_weak();
        app.on_add_camera(move || {
            let Some(dialog) = dialog_weak.upgrade() else {
                return;
            };
            dialog.set_camera_name("".into());
            dialog.set_camera_room("".into());

            if let Err(error) = dialog.show() {
                eprintln!("Could not open camera setup: {error}");
                return;
            }
            // center dialog on app window
            if let Some(app) = app_weak.upgrade() {
                let position = app.window().position();
                let app_size = app.window().size();
                let dialog_size = dialog.window().size();
                let x = position.x + (app_size.width as i32 - dialog_size.width as i32) / 2;
                let y = position.y + (app_size.height as i32 - dialog_size.height as i32) / 2;
                dialog.window().set_position(PhysicalPosition::new(x, y));
            }
        });
    }

    {
        // a mess but straight forward | saving camera
        let feeds = Rc::clone(&feeds);
        let dialog_weak = dialog.as_weak();

        dialog.on_save_camera(move |name, room| {
            let index = feeds.row_count();
            let offset = (index % 5) as f32 * GRID_SIZE;
            //creates a new camera feed
            feeds.push(CameraFeed {
                name,
                room,
                x: GRID_SIZE + offset,
                y: GRID_SIZE + offset,
                width: CAMERA_WIDTH,
                height: CAMERA_HEIGHT,
            });

            if let Some(dialog) = dialog_weak.upgrade()
                && let Err(error) = dialog.hide()
            {
                eprintln!("Could not close camera setup: {error}");
            }
        });
    }

    {
        let dialog_weak = dialog.as_weak();
        dialog.on_cancel(move || {
            if let Some(dialog) = dialog_weak.upgrade()
                && let Err(error) = dialog.hide()
            {
                eprintln!("Could not close camera setup: {error}");
            }
        });
    }

    center_window(welcome.window());
    welcome.run()?;
    Ok(())
}
