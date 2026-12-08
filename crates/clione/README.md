# Clione Engine

This is a Game Engine for CLI Games. It is based on ECS (Entity Component System) and written in Rust.

`DefaultPlugin` installs the core, rendering, input, and terminal I/O plugins.
Use it from a real terminal; applications that need to manage terminal I/O
themselves can install the core, render, and input plugins individually.
