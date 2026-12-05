# gpui-todo-app
todo app using GPUI framework
# Resources
- [gpui-kit doc](https://gpui-kit.com/docs/)
  - gpui-kit and gpui crates are kinda the same, but gpui-kit have custom elements if i understand correctly
- [zed repo](https://github.com/zed-industries/zed/blob/main/crates)
- [simple gpui todo app made by other one that i take inspration from..uhhm a lot -.-](https://github.com/SeanPedersen/gpui-todo-app)
# Notes
- Elements built with Style in a css style
- main axis is the horizontal one, the other is cross axis which is the vertical one
- flex is a property that give alignment and layout functions to a div, in order to work need a child that the properties will impl on that child
- flex functions doesn't work on nested child's children
- learn gpui from gpui-kit
- if you change entity, make `cx.notify()`
- take available space => `flex_1()`
- take "parent's" full high and width  => `size_full()`
- padding is a reserve space for one element/child
# Todo
- what is Entity ?
