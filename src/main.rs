use gpui_kit::{
    AppContext, Bounds, Entity, IntoElement, ParentElement, Render, SharedString, Styled,
    Subscription, TitlebarOptions, Window, WindowBounds, WindowOptions,
    base::{
        Input, StyledExt, h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    component::{blue_900, gray_400, gray_600, gray_900, red_900, scroll::ScrollableElement},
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
    // NOTE don't know what this is
    _subscription: Vec<Subscription>,
}

impl TodoApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        let _subscription = vec![
            cx.subscribe_in(&input, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_todo(window, cx);
                }
            }),
        ];

        Self {
            input,
            todos: Vec::new(),
            _subscription,
        }
    }

    fn add_todo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title: String = self.input.read(cx).value().into();
        if title.is_empty() {
            return;
        }

        self.todos.push(Todo {
            title,
            completed: false,
        });

        self.input.update(cx, |input, cx| input.clean(window, cx));
        cx.notify();
    }

    fn _remove_todo(&mut self) {}
}

impl Render for TodoApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let todo_box_properties = div().flex().items_center().justify_center();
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
        let input_properties = div()
            .justify_end()
            .w_full()
            .bg(red_900())
            .h_10()
            .rounded_md()
            .p_1();
        let todos_list_properties = div().bg(gray_900()).size_full();
        /*
         NOTE want all todos to be within the gray box, current behavior even with
         size_full() (which should fill the rest space with inner box). i don't know
         why it kept allocating more space after the vertical edge of todos list box
        */
        let todos_list = v_flex()
            .overflow_scrollbar()
            .border_1()
            .border_color(gray_400())
            .children(self.todos.iter().map(|todo| {
                let completed = match todo.completed {
                    false => "Uncompleted",
                    true => "Done",
                };
                h_flex()
                    .border_y_1()
                    .border_color(gray_400())
                    .bg(gray_600())
                    .p_3()
                    .gap_5()
                    .child(completed)
                    .child(todo.title.clone())
            }));

        todo_box_properties.child(todo_box.children([
            todo_header,
            input_properties.child(Input::new(&self.input)),
            todos_list_properties.child(todos_list),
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
