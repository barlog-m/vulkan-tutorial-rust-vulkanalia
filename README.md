# Vulkan Tutorial in Rust using Vulkanalia

This Vulkan Tutorial implementation https://docs.vulkan.org/tutorial/latest/00_Introduction.html

It uses [Vulkanalia](https://github.com/KyleMayes/vulkanalia)

To make this example work you have to compile that lonely shader by executing `compile.sh` or `compile.ps1` inside `shaders` folder.

You also need to have the [Vulkan SDK](https://www.vulkan.org) and [Rust](https://rust-lang.org) installed.

Coordinates

Z-up, and floor is XY plane. Like in Blender.

To convert png texture to ktx2 use tool https://github.com/cwfitzgerald/ctt

BC7 format
BC5_UNORM for normal maps, BC4_UNORM for single-channel. For normal maps, encode the source as two-channel first — BC5 ignores blue.

```
ctt albedo.png -o albedo.ktx2 -f bc7 --quality slow --mipmap
```

```
ktx validate albedo.ktx2
ktx info albedo.ktx2
```
