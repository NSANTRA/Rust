// Copyright 2023 Google LLC
// SPDX-License-Identifier: Apache-2.0

mod widgets;

use widgets::{Widget, label::Label, window::Window, button::Button};

fn main() {
    let mut window = Window::new("Rust GUI Demo 1.23");
    window.add_widget(Box::new(Label::new("This is a small text GUI demo.")));
    window.add_widget(Box::new(Button::new("Click me!")));
    window.draw();
}