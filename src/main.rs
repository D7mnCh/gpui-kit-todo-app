use gpui_kit::{
    App, AppContext, Bounds, Entity, IntoElement, ParentElement, Render, SharedString, Styled,
    TitlebarOptions, Window, WindowBounds, WindowOptions,
    base::{Input, StyledExt, input::InputState},
    component::{blue_900, gray_400, gray_900, red_900},
    div, green,
    prelude::Context,
    px, size,
};

struct Todo {
    title: String,
    completed: bool,
}

struct TodoApp {
    input: Entity<InputState>,
    todos: Vec<Todo>,
}

impl TodoApp {
    fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            input: cx.new(|cx| InputState::new(window, cx)),
            todos: Vec::new(),
        }
    }
}

impl Render for TodoApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let todo_box_pos = div().flex().items_center().justify_center();
        let todo_box = div()
            .v_flex()
            .w_2_3()
            .h_4_5()
            .bg(blue_900())
            .border_1()
            .border_color(gray_400())
            .gap_3()
            .p_2();
        let todo_header = div().child("TODO").text_center().text_color(green());

        let input_pos = div()
            .justify_end()
            .w_full()
            .bg(red_900())
            .h_10()
            .rounded_md()
            .p_1();

        let todos_pos = div().bg(gray_900()).size_full();

        todo_box_pos.child(todo_box.children([
            todo_header,
            input_pos.child(Input::new(&self.input)),
            todos_pos,
        ]))
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);

        let bound = Bounds::centered(None, size(px(500.), px(500.)), cx);
        let title_bar = Some(TitlebarOptions {
            title: Some(SharedString::new("Todo")),
            ..Default::default()
        });
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bound)),
            titlebar: title_bar,
            ..Default::default()
        };

        // NOTE want to ?, but didn't work
        cx.open_window(window_options, |window, cx| {
            cx.new(|cx| TodoApp::new(window, cx))
        })
        .expect("Failed to open window");
    });
}
