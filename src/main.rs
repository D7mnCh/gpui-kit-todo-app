use gpui_kit::{
    AppContext, Bounds, Entity, IntoElement, ParentElement, Render, SharedString, Styled,
    Subscription, TitlebarOptions, Window, WindowBounds, WindowOptions,
    base::{
        Input, StyledExt, h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    component::{
        blue_900,
        button::{Button, ButtonVariants},
        gray_400, gray_600, gray_900, red_900,
        scroll::ScrollableElement,
    },
    div, green,
    prelude::Context,
    px, size,
};

struct Todo {
    id: usize,
    title: String,
    completed: bool,
}

struct TodoApp {
    input: Entity<InputState>,
    todos: Vec<Todo>,
    next_todo_id: usize,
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

        let todos = vec![
            Todo {
                id: 0,
                title: String::from("1"),
                completed: false,
            },
            Todo {
                id: 1,
                title: String::from("2"),
                completed: false,
            },
            Todo {
                id: 2,
                title: String::from("3"),
                completed: false,
            },
            Todo {
                id: 3,
                title: String::from("4"),
                completed: false,
            },
            Todo {
                id: 4,
                title: String::from("5"),
                completed: false,
            },
            Todo {
                id: 5,
                title: String::from("6"),
                completed: false,
            },
        ];

        Self {
            next_todo_id: todos.len(),
            input,
            todos,
            _subscription,
        }
    }

    fn add_todo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title: String = self.input.read(cx).value().into();
        if title.is_empty() {
            return;
        }

        self.todos.push(Todo {
            id: self.next_todo_id,
            title,
            completed: false,
        });
        self.next_todo_id += 1;

        self.input.update(cx, |input, cx| input.clean(window, cx));
        cx.notify();
    }

    fn toggle_complition(&mut self, todo_id: usize, cx: &mut Context<Self>) {
        // was indexing by id to get todo, this is not correct cuz if the id=10,
        // and todos.len() = 1, i get out of bound. should get todo by using id
        // to "search"(not using it to index). So there's a deference between id and index
        let Some(todo) = self.todos.iter_mut().find(|todo| todo.id == todo_id) else {
            return;
        };
        todo.completed.toggle();
        cx.notify();
    }
    fn remove_todo(&mut self, todo_id: usize, cx: &mut Context<Self>) {
        if !self.todos.is_empty() {
            let Some(todo_indx) = self.todos.iter_mut().position(|todo| todo.id == todo_id) else {
                return;
            };
            let _ = self.todos.remove(todo_indx);
            self.next_todo_id -= 1;
            cx.notify();
        }
    }
}

impl Render for TodoApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
        // flex_1 => take availabe space parent space, min_h_0 => don't over take space
        let todos_list_properties = div().flex_1().min_h_0().bg(gray_900());
        let todos_list = v_flex()
            // BUG overflow_scrollbar() doesn't show vertical scroll bar, but only the horizontal one
            .overflow_y_scrollbar()
            .border_1()
            .border_color(gray_400())
            .children(self.todos.iter().map(|todo| {
                let completed = match todo.completed {
                    false => "Uncompleted",
                    true => "Done",
                };
                let id = todo.id;

                h_flex()
                    .border_y_1()
                    .border_color(gray_400())
                    .bg(gray_600())
                    .p_3()
                    .gap_3()
                    // TODO disconnect remove/done button box from todo title box and make (only) scrollable
                    .child(
                        Button::new(("toggle-complete", id))
                            .primary()
                            .label(completed)
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.toggle_complition(id, cx)),
                            ),
                    )
                    .child(
                        Button::new(("remove-todo", id))
                            .primary()
                            .label("remove")
                            .on_click(cx.listener(move |this, _, _, cx| this.remove_todo(id, cx))),
                    )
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

        let bound = Bounds::centered(None, size(px(600.), px(500.)), cx);
        let title_bar_options = Some(TitlebarOptions {
            title: Some(SharedString::new("Todo")),
            ..Default::default()
        });
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bound)),
            titlebar: title_bar_options,
            ..Default::default()
        };

        cx.open_window(window_options, |window, cx| {
            cx.new(|cx| TodoApp::new(window, cx))
        })
        .expect("Failed to open window");
    });
}
