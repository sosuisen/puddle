# Puddle

A puddle that lives on your desktop.
It walks on the screen, sleeps in bright places, and looks for a bright place in dark places.

## Run

```
cargo run -p puddle --release
```

To quit, right-click the tray icon and choose "終了".

## Drawing

Puddle draws up to 30 frames each second.
It draws with the software renderer of Freya.
To draw with OpenGL, set the environment variable `FREYA_RENDERER` to `opengl`.

## Log

Puddle writes a log to `%LOCALAPPDATA%\puddle\puddle.log`. The times are in UTC.

- A `load` line every minute shows the number of frames and the time that each kind of work took.
- A `the frame loop stopped` line shows that the mascot stopped moving, and which step did not come.
- When the redraw is the step that did not come, Puddle asks for it again each second.

At the start, a log over 1MB is renamed to `puddle.old.log`.

## Notes

The color sensor and the cursor reading work only on Windows.
On other systems, Puddle acts as if the screen is always bright.
