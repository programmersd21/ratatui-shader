Output assets/demo.gif

Set Shell "bash"
Set FontSize 14
Set Width 1100
Set Height 620
Set Framerate 60
Set Padding 12
Set Theme "Catppuccin Mocha"

Type "cargo run --example overlay"
Enter
Sleep 2.5s

# raymarch preset starts by default, switch to plasma
Type "1"
Sleep 2.5s

# switch to wave ribbons
Type "3"
Sleep 2.5s

# back to 3d raymarched sphere
Type "2"
Sleep 2.5s

Type "q"
Sleep 500ms
