# Khronos Vulkan Tutorial with Ash

I have followed the Vulkan tutorial published on the official Vulkan
documentation ([Vulkan tutorial](https://docs.vulkan.org/tutorial/latest/00_Introduction.html))
and compiled it down in this repository. This served me as a way
to learn Vulkan myself, as well as get more acquainted with rust as a
programming language. As you may see, the official tutorial is all written in
C++, so some translation was necessary, but it should follow their
implementation pretty closely. The tutorial on the Vulkan documentation was
based on the one written by Alexander Overvoorde, licensed under
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).

I chose to use Ash for this as it seems to be most widely used crate and it's
the closest to "the real deal". But everything is unsafe and you need to take
care of memory management.

## Structure

Except for the first couple of chapters, every commit should be equivalent to
a chapter of the tutorial. At least on 04/11/2025 this is the case.

## Building and running

The only requirement for this project that is not a crate would be the Vulkan
SDK: https://vulkan.lunarg.com/

This SDK can be used for a number of things related to Vulkan, but for this
project specifically, we mostly need it to compile the shaders. I made this
project on a Windows machine, so there is a compile.bat file included with the
command to compile the shaders. But you don't really need it as I also included
a build.rs file that automatically compiles the shaders every time you build
the project as well. For both of these, you should check that the path to the
Vulkan SDK is set correctly for it to work on your end.

Other than that, it's a rust project, so your standard way of running should
work fine:

```
cargo run
```

## Assets

I have used the same assets that were used in the official tutorial. One of which was a [Viking Room](https://sketchfab.com/3d-models/viking-room-a49f1b8e4f5c4ecf9e1fe7d81915ad38) by [niglegoh](https://sketchfab.com/nigelgoh) licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

Earlier in the project, when texture mapping was first introduced, I have also used this [CC0](https://creativecommons.org/public-domain/cc0/) licensed [image](https://pixabay.com/photos/statue-sculpture-figure-1275469/).