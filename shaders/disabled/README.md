# Disabled replacements

These hand-written mesh shaders shipped in v0.4.6–v0.4.8 and are not built or shipped since v0.4.9,
because they cause vertex explosions on palms, plants and ground cover (issue #16). The layer uses
its own translated shader for these hashes instead.

- `adc5c689b0552cc2` rigid prop foliage, `89a622617919c92a` skinned prop foliage (both use `foliage_mesh_common.hlsli`)
- `a6a6702e5c2a8ba9` ground cover
- `b7a81f5b96f4ca93` PBR meshlet shader (removed with the others in the user test that cleared the bug; not shown to be faulty)

Foliage (`foliage_mesh_common.hlsli`), found offline on an RTX 3050 by drawing made-up plants with the replacement
and with the translation:

- The rigid shader picked its meshlet with a division inside a branch. In direct draws it then drew garbage that
  changed from run to run, with no packed group involved. The same division outside the branch draws the right
  triangles. One player saw no fault with the fixed files in
  one session. Whether this was all of issue #16 is not known.
- The cause given here before (packed groups mixing `subV` and `subP`, and each meshlet's own counts) does not hold
  for these two: the translation computes the same. It is unchecked for `a6a6702e5c2a8ba9`.
- User data is now read at a row the driver cannot know (`USER_ZERO`, #2811). That dword (`ud[4].y`) exists only in
  translations made for NVIDIA, so on other cards these two files must stay out or read the plain row.
- A wave whose vertices belong to one instance samples the wind field once.

To see them: build both `.dxil` files into an isolated copy's `shader-replace` folder and start it with
`LARP_PLANT_TRIAL=1`. Without that the layer skips them as before. With it, a translation that has no zero dword
at its place keeps the translation. The variable and the two files change the startup manifest's identity, so
the first start with them is slower; translations and other settings' caches are not touched.

Before one goes back to `../replace/`: see it in the game with plants near and in motion, handle cards without the
zero dword, take its name out of `retired_shaders.rs`, and expect the shader cache identity to change.
