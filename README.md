cargo run -p readme-stuff-cli

cargo run -p readme-stuff-cli -- --text-only --text-file path/to/text.txt name_of_file.svg width height --text-align (left|center|right) -c

## Style

Set in `readme.toml`, or on the Style screen of the TUI (`S`):

```toml
theme = "bloody-mary"  # matrix | bloody-mary | winter
color = "red"          # green | cyan | blue | purple | pink | red | orange | yellow | white | rainbow
canvas = "auto"        # auto | dark | black | white | ice | teal | navy | wine | forest | plum
```

- `matrix`: falling glyph rain. Made for `green`,  `auto` canvas is `dark`
- `bloody-mary`: blood splats that drip and fade. Made for `red`, `auto` canvas is `white`
- `winter`: icy paisley with falling snowflakes. Made for `blue`, `auto` canvas is `teal`

`color` is the colour of the animation and the widgets, `canvas` is the colour behind them
