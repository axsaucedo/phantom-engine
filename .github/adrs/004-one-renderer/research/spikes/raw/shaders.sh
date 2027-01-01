#!/bin/sh
# Makes the SPIR-V that Vulkan takes from the 2 shaders, with glslc of the Vulkan SDK or of Ubuntu. It runs before the build, since git keeps no compiled files.
here=$(dirname "$0")/src
for s in vert frag; do
    { echo '#version 450'; [ $s = frag ] || printf '#define VERTEX gl_VertexIndex\nlayout(push_constant) uniform Push { vec2 size; } push;\n#define SIZE push.size\n'; cat "$here/shape.$s"; } | glslc -O -fshader-stage=$s - -o "$here/shape.$s.spv" || exit 1
done
