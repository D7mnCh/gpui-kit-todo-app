# Ai Disclosure
- code %99.8 written by me (yes.. me not him)
- used to ask quastions about the framework and the idiomatic way to write impl (after try/did one by me) in iodiomatic rust
# Gpui-todo-app
todo app using gpui-kit framework

<!--![todo app screenshot](./todo-app.png)-->
<img src="./todo-app.png" alt="todo app screenshot" width="400" height= "400"/>

# Some Features
- todo title impl line wrapping
- impl scrolling  with a "scrollbar"...
- elements resize while resizing the window
# Resources
- [gpui-kit doc](https://gpui-kit.com/docs/)
  - gpui-kit and gpui crates are kinda the same, but gpui-kit have custom elements if i understand correctly
- [zed repo](https://github.com/zed-industries/zed/blob/main/crates)
- [simple gpui todo app made by other one that i take inspration from..uhhm a lot -.-](https://github.com/SeanPedersen/gpui-todo-app)
# Notes taken while developing
- Elements built with Style in a css style
- main axis is the horizontal one, the other is cross axis which is the vertical one
- flex is a property that give alignment and layout functions to a div, in order to work need a child that the properties will impl on that child
- flex functions doesn't work on nested child's children
- learn gpui from gpui-kit
- if you change entity, make `cx.notify()`
- take available space => `flex_1()`
- take "parent's" full high and width  => `size_full()`
- padding is a reserve space for one element/child
- properties get impl for all child and not only one (if have multiple)
- giving a size to a label == line wrapping, without it, label width keep growing based on text length. can chose to give min 0 size just to let label to be a text wrappable
