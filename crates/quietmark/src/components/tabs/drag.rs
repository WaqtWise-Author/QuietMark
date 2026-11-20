//! Native mouse polling keeps a tab drag alive outside WebView2's client area.
//! HTML dragend coordinates are unreliable when Windows receives the drop.

use crate::state::AppState;
use crate::tabs::TabId;
use dioxus::desktop::{tao::dpi::LogicalPosition, window};
use dioxus::prelude::*;
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE, VK_LBUTTON};
use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

fn cursor() -> Option<POINT> {
    let mut point = POINT { x: 0, y: 0 };
    // SAFETY: point is a valid writable POINT for the duration of the call.
    (unsafe { GetCursorPos(&mut point) } != 0).then_some(point)
}

fn pressed(key: u16) -> bool {
    // SAFETY: querying a virtual-key code has no pointer or lifetime requirements.
    unsafe { GetAsyncKeyState(i32::from(key)) < 0 }
}

pub(super) fn start(mut state: AppState, id: TabId) {
    let Some(origin) = cursor() else {
        return;
    };
    let desktop = window();
    spawn(async move {
        let mut dragging = false;
        let mut cancelled = false;
        while pressed(VK_LBUTTON) {
            if pressed(VK_ESCAPE) {
                cancelled = true;
                break;
            }
            let Some(point) = cursor() else {
                cancelled = true;
                break;
            };
            let dx = f64::from(point.x) - f64::from(origin.x);
            let dy = f64::from(point.y) - f64::from(origin.y);
            // Eight physical pixels prevents a click becoming a drag.
            dragging |= dx * dx + dy * dy >= 64.0;
            if dragging {
                let Ok(position) = desktop.window.inner_position() else {
                    break;
                };
                let scale = desktop.window.scale_factor();
                let x = (f64::from(point.x) - f64::from(position.x)) / scale;
                let y = (f64::from(point.y) - f64::from(position.y)) / scale;
                document::eval(&format!("window.QuietMarkTabs?.update({id}, {x}, {y});"));
            }
            tokio::time::sleep(std::time::Duration::from_millis(16)).await;
        }
        if cancelled || !dragging {
            document::eval("window.QuietMarkTabs?.cancel();");
            return;
        }
        let Some(point) = cursor() else {
            document::eval("window.QuietMarkTabs?.cancel();");
            return;
        };
        let Ok(position) = desktop.window.inner_position() else {
            return;
        };
        let size = desktop.window.inner_size();
        let scale = desktop.window.scale_factor();
        let x = (f64::from(point.x) - f64::from(position.x)) / scale;
        let y = (f64::from(point.y) - f64::from(position.y)) / scale;
        // A small dead band avoids accidental detach at the client boundary.
        let outside = x < -16.0
            || y < -16.0
            || x > f64::from(size.width) / scale + 16.0
            || y > f64::from(size.height) / scale + 16.0;
        if outside {
            document::eval("window.QuietMarkTabs?.cancel();");
            state.detach_tab(
                id,
                Some(LogicalPosition::new(
                    (f64::from(point.x) / scale - 120.0) as i32,
                    (f64::from(point.y) / scale - 24.0) as i32,
                )),
            );
        } else {
            let script = format!("return window.QuietMarkTabs?.finish({id}, {x}, {y}) ?? null;");
            if let Ok(Some(target)) = document::eval(&script).join::<Option<TabId>>().await {
                state.move_tab(id, target);
            }
        }
    });
}
