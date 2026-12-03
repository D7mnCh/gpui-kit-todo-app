use gpui_kit::{
    AppContext, Bounds, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Subscription, TitlebarOptions,
    Window, WindowBounds, WindowOptions,
    assets::Assets,
    base::{
        Input, StyledExt, h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    component::{
        blue_900,
        button::{Button, ButtonVariants},
        checkbox::Checkbox,
        gray_400, gray_600, gray_800, gray_900,
        label::Label,
        scroll::ScrollableElement,
    },
    div, green,
    prelude::Context,
    px, rems, size,
};

struct Todo {
    id: usize,
    title: String,
    completed: bool,
}

struct TodoApp {
    input: Entity<InputState>,
    todos: Vec<Todo>,
    // ScrollHandle needed when want to customize the position of the scrolling of an element
    todo_list_scroll_handle: ScrollHandle,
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
                title: String::from(
                    " Large text is formatted text with a font size much bigger than normal so it’s easier for people with low vision to read, typically at least 18 points (about 24px on the web). Large-text formats can also include other changes to improve readability, and web standards define large text as 18pt. ",
                ),
                completed: false,
            },
        ];

        Self {
            next_todo_id: todos.len(),
            input,
            todos,
            todo_list_scroll_handle: ScrollHandle::new(),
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

    fn toggle_completion(&mut self, todo_id: usize, cx: &mut Context<Self>) {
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
            cx.notify();
        }
    }
}

impl Render for TodoApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().items_center().justify_center().bg(gray_900());
        // container == properties
        let root_container = div()
            .v_flex()
            .w_2_3()
            .h_4_5()
            .bg(blue_900())
            .border_1()
            .border_color(gray_400())
            .rounded_md()
            .gap_3()
            .p_2();

        let header = div().child("Tasks").text_center().text_color(green());
        let input_container = div().w_full().bg(gray_800()).rounded_md().p_1();
        // flex_1 => take available space parent space, min_h_0 => don't over take space
        let todo_list = div()
            .flex_1()
            .min_h_0()
            .pr_4()
            // .debug_below()
            .child(
                v_flex()
                    .gap_1()
                    .id("todo-list")
                    .size_full()
                    .track_scroll(&self.todo_list_scroll_handle)
                    .overflow_y_scroll()
                    .children(self.todos.iter().map(|todo| {
                        let id = todo.id;

                        h_flex()
                            .border_1()
                            .justify_between()
                            .border_color(gray_400())
                            .rounded_md()
                            .bg(gray_600())
                            .p_2()
                            .child(
                                Checkbox::new(("toggle-todo-complete", id))
                                    .checked(todo.completed)
                                    .on_change(cx.listener(move |this, _, _, cx| {
                                        this.toggle_completion(id, cx)
                                    })),
                            )
                            .child(
                                Label::new(todo.title.clone())
                                    // wrapping works by giving a width for label
                                    .w_3_5()
                                    .line_height(rems(1.5)),
                            )
                            .child(
                                Button::new(("remove-todo", id))
                                    .primary()
                                    .label("remove")
                                    .on_click(
                                        cx.listener(move |this, _, _, cx| this.remove_todo(id, cx)),
                                    ),
                            )
                    })),
            )
            .child(
                div()
                    .size_full()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_neg_2()
                    .vertical_scrollbar(&self.todo_list_scroll_handle),
            );

        root.child(
            root_container.children([
                header.into_any_element(),
                input_container
                    .child(Input::new(&self.input))
                    .into_any_element(),
                todo_list.into_any_element(),
            ]),
        )
    }
}

fn main() {
    gpui_kit::application().with_assets(Assets).run(|cx| {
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
