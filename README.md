# Speech balloon

[日本語](README.ja.md)

A **drawing function** for [sss-zine](https://github.com/sosuisen/sss-zine).
It draws one speech balloon of comics. The body is an ellipse or a rounded rectangle. The tail is a triangle or a curved shape. You choose the border and the fill. The outline and the width of the border can wobble, for a hand-drawn look.

In the menu of the app, its name is "フキダシ".

## Fields

| Label | Field | Range | Default | Meaning |
| --- | --- | --- | --- | --- |
| Body shape | `body_shape` | `Ellipse`, `RoundedRectangle` | `Ellipse` | The shape of the body. |
| Corner radius | `corner_radius` | 0 to 10000 | 16 | The radius of the corners of a rounded rectangle, in pixels of the sheet. It is never more than half the short side of the body. An ellipse does not use it. |
| Tail shape | `tail_shape` | `Triangle`, `CurlyA`, `CurlyB` | `Triangle` | The shape of the tail. A curly tail leaves the body in the direction of the tail and bends to one side on its way. `CurlyA` bends counterclockwise, and `CurlyB` bends clockwise. Its tip is 30° away from the direction of the tail. |
| Tail direction | `tail_angle` | 0 to 360 | 40 | The direction of the tail from the center of the body, in degrees. 0 is to the right, and 90 is down. |
| Tail length | `tail_length` | 1 to 10000 | 30 | The straight distance from the outline of the body to the tip, in pixels of the sheet. |
| Tail base width | `tail_width` | 1 to 10000 | 24 | The width of the base of the tail along the outline of the body, in pixels of the sheet. |
| Tail size | `tail_sizing` | `Fixed`, `Scaled` | `Fixed` | What the tail does when the frame changes. See "The frame size". |
| Border style | `border_style` | `None`, `Solid`, `Dashed`, `Dotted`, `Double` | `Solid` | The kind of the border. |
| Border width | `border_width` | 0.5 to 10000 | 2 | The width of the border at its widest, in pixels of the sheet. It is never more than 40% of the short side of the frame. |
| Width wobble | `width_wobble` | 0 to 1 | 0 | How thin the border can get. At 0, the width does not change. At 1, the thinnest part is 20% of the width. |
| Border color | `border_color` | a color | `000000` | The color of the border. |
| Fill | `fill_style` | `None`, `Solid` | `Solid` | Whether the inside of the balloon is filled. |
| Fill color | `fill_color` | a color | `ffffff` | The color of the fill. |
| Outline wobble | `wobble` | 0 to 1 | 0 | How far the outline of the body dents in from an ellipse or a rounded rectangle. At 0, it does not dent. At 1, the deepest dent is 10% of the short side of the body. The tail does not wobble. |
| Seed | `seed` | a whole number | a random value | The same seed gives the same wobble. |

- The border style and the fill cannot both be `None`. The app shows an error.
- The border goes around the body and the tail as one line. Its corners are round.
- A double border is two lines. The width of each line and the gap between them are both the border width. When the tail is short and narrow, the inner line does not go into the tail. It goes only around the body.

## The frame size

The figure is drawn again for the size of its frame. The width of the border stays the same in every frame.

- **Without a frame:** the body is 160 by 100. The picture grows for the tail. A new figure starts with a frame of this size.
- **A wide or a tall frame:** the body fills the frame and leaves room for the tail. An ellipse becomes wide or tall with the frame.
- **A fixed tail:** the length and the width of the tail stay as you entered them. They do not change with the frame.
- **A scaled tail:** the tail grows and shrinks from the picture without a frame. When the frame becomes twice as wide, the tail also reaches twice as far to the side. So a slanted tail leans to the side in a wide frame.
- **A small frame:** the tail is never longer than half of the frame in its direction. Its base is never wider than 40% of the short side of the frame. The border is never wider than 40% of the short side.
- **A large frame:** a dashed or a dotted border gets more dashes or dots, up to 2,000. In a larger frame, the gaps and the dashes become longer.

While the user drags a handle, the app stretches the figure. When the user lets go, the figure is drawn again.

## Build and install

You need [Rust](https://rustup.rs/), installed with rustup.

```
cargo preview           # open a window that draws the balloon
cargo test              # run the tests
cargo wasm              # build and check dist/df-balloon.wasm
./install.sh            # macOS and Linux: copy the plugin file into the app
.\install.ps1           # Windows: copy the plugin file into the app
```

Start sss-zine again after the file is copied.

The rules of a drawing function are in [docs/rules.md](docs/rules.md).

## License

MIT. See [LICENSE](LICENSE).
