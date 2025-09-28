
pub mod prelude {
	pub use toybox::prelude::*;
	pub use super::ui;

	pub use std::hash::{DefaultHasher, Hash, Hasher};
	pub use std::collections::HashMap;

	pub use bitflags::bitflags;

	pub fn default<T: Default>() -> T {
		T::default()
	}
}

pub mod ui;

use prelude::*;

fn main() -> anyhow::Result<()> {
	unsafe {
		std::env::set_var("RUST_BACKTRACE", "1");
	}

	toybox::run("toybox ui", App::new)
}

struct App {
	ui_system: ui::UiSystem,

	value: i32,
}

impl App {
	fn new(ctx: &mut toybox::Context) -> anyhow::Result<App> {
		Ok(App {
			ui_system: ui::UiSystem::new(&mut ctx.gfx)?,

			value: 0,
		})
	}
}

impl toybox::App for App {
	fn present(&mut self, ctx: &mut toybox::Context) {
		self.ui_system.start_frame(&mut ctx.input);

		let ui_params = ui::Parameters {
			gfx: &mut ctx.gfx,
			input: &mut ctx.input,
			bus: &mut ctx.bus,

			ui_system: &mut self.ui_system,
		};

		ui::build(ui_params, |ui| {
			ui.horizontal_layout(|_| {
				ui.vertical_layout(|layout| {
					layout.draw_rect(Color::grey_a(0.0, 0.5));
					layout.with_layout(|layout| {
						layout.set_padding(8.0);
					});

					ui.text("Hello");

					if ui.button("Add") {
						self.value += 1;
					}

					if ui.button("Remove") {
						self.value -= 1;
					}
				});

				ui.vertical_layout(|layout| {
					layout.draw_rect(Color::grey_a(0.0, 0.5));
					layout.with_layout(|layout| {
						layout.set_padding(8.0);
					});

					ui.text(format!("Count: {}", self.value));

					for _ in 0..self.value {
						ui.text("Hello");
					}
				});
			});
		});

		self.ui_system.end_frame(&mut ctx.gfx);
	}
}