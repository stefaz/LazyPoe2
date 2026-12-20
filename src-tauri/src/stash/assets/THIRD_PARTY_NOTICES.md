# Third-party notices: stash reader

The stash reader (`src-tauri/src/stash/`) is a Rust port of the stash reader of greesyB's
Exiled Exchange 2 fork, https://github.com/greesyB/Exiled-Exchange-2-stashvalue (MIT), which
began as a port of poe2-stash-tracker by Payton (turlockmike),
https://github.com/turlockmike/poe2-stash-tracker (MIT).

The files in this folder come from the Exiled Exchange 2 fork, unchanged but for whitespace:

- `layouts.json`: the special stash tabs' cell positions and item names (first converted from
  poe2-stash-tracker's layouts, then rebuilt and corrected in the fork).
- `frames.json`: the cell frame templates, converted from poe2-stash-tracker's frame images.
- `digits.json`, `digits-1080.json`: stack-count digit templates learned in the fork.

The method (frame rings matched with the cell's middle left out, the tab told by its cells'
arrangement, counts read by matching the white digits) is poe2-stash-tracker's, as the fork
refined it (fixed positions, the panel search, small text, rounded counts).

## poe2-stash-tracker

```
MIT License

Copyright (c) 2026 Payton

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Exiled Exchange 2 (and the stashvalue fork)

```
MIT License

Copyright (c) 2020 Alexander Drozdov

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
