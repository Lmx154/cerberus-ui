use std::time::Duration;

use eframe::egui;

use crate::bridge::AppBridge;
use crate::frontend::ClockView;

pub struct CerberusApp {
    bridge: AppBridge,
    clock_view: ClockView,
}

impl CerberusApp {
    pub fn new(_creation_context: &eframe::CreationContext<'_>) -> Self {
        Self {
            bridge: AppBridge::new(),
            clock_view: ClockView::new(),
        }
    }
}

impl eframe::App for CerberusApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.bridge.tick();
        self.clock_view.render(ctx, self.bridge.state());
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}