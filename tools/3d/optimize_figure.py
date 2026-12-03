"""Shrink a Tripo figure for shipping (Blender headless):

    blender -b --factory-startup --python tools/3d/optimize_figure.py -- in.glb out.glb 80000 2048 1024 [yaw_deg]

Decimates to ~80k triangles, turns the figure to face +Z (glTF front, the
direction the app's start view looks from), bakes that turn into the
vertices (the app's GLB reader ignores node transforms) and exports WebP
maps: base colour at the 4th argument, metallic-roughness and normal at the
5th. yaw_deg (default -90) is the turn about Blender's Z axis: Tripo figures
face +X, which -90 sends to -Y (= glTF +Z).
"""
import bpy, sys, os, math, mathutils

args = sys.argv[sys.argv.index('--') + 1:]
src, dst, tris, tex, small = args[:5]
tris, tex, small = int(tris), int(tex), int(small)
yaw = math.radians(float(args[5])) if len(args) > 5 else math.radians(-90)

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src)
meshes = [o for o in bpy.context.scene.objects if o.type == 'MESH']
for ob in meshes:
    bpy.context.view_layer.objects.active = ob
    for o in bpy.context.scene.objects:
        o.select_set(o is ob)
    n = sum(len(p.vertices) - 2 for p in ob.data.polygons)
    if n > tris:
        m = ob.modifiers.new('dec', 'DECIMATE')
        m.ratio = tris / n
        bpy.ops.object.modifier_apply(modifier='dec')
    print('tris', n, '->', sum(len(p.vertices) - 2 for p in ob.data.polygons))
    # Bake the node transform and the turn into the vertices.
    ob.data.transform(mathutils.Matrix.Rotation(yaw, 4, 'Z') @ ob.matrix_world)
    ob.parent = None
    ob.matrix_world = mathutils.Matrix.Identity(4)
    ob.data.update()
for img in bpy.data.images:
    if img.size[0] <= 0:
        continue
    low = img.name.lower()
    is_color = low.startswith(('color', 'basecolor', 'base_color', 'diffuse'))
    want = tex if is_color else small
    if img.size[0] > want:
        img.scale(want, want)
    print('image', img.name, img.size[0])
bpy.ops.export_scene.gltf(
    filepath=dst, export_format='GLB', export_image_format='WEBP',
    export_image_quality=82, export_draco_mesh_compression_enable=False,
    export_apply=True, export_yup=True, export_tangents=False,
)
print('size', os.path.getsize(dst))
