"""The stage the prototype is shot on: a gradient sky, three lights, a dark deck with crates, a camera, a render."""
import math

import bpy
from mathutils import Matrix, Vector

import materials
from vanguard import lin


def glow_mat(name, rgb, power):
    """A material lit from within, `power` its emission's strength."""
    m = materials.plain(name, lin(rgb), rough=0.3)
    b = m.node_tree.nodes['Principled BSDF']
    b.inputs['Emission Color'].default_value = (*lin(rgb), 1.0)
    b.inputs['Emission Strength'].default_value = power
    return m


def lights_and_world():
    """The sky and the key, rim and fill lights, AgX's view."""
    for ob in list(bpy.data.objects):
        if ob.type in ('LIGHT', 'CAMERA'):
            bpy.data.objects.remove(ob, do_unlink=True)
    sc = bpy.context.scene
    sc.render.film_transparent = False
    sc.view_settings.view_transform = 'AgX'
    sc.view_settings.look = 'AgX - Medium High Contrast'
    w = sc.world or bpy.data.worlds.new('world')
    sc.world = w
    w.use_nodes = True
    nt = w.node_tree
    nt.nodes.clear()
    coord = nt.nodes.new('ShaderNodeTexCoord')
    sep = nt.nodes.new('ShaderNodeSeparateXYZ')
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    bg = nt.nodes.new('ShaderNodeBackground')
    out = nt.nodes.new('ShaderNodeOutputWorld')
    nt.links.new(coord.outputs['Generated'], sep.inputs[0])
    nt.links.new(sep.outputs['Z'], ramp.inputs[0])
    ramp.color_ramp.elements[0].position = 0.0
    ramp.color_ramp.elements[0].color = (*lin((128, 110, 100)), 1)
    ramp.color_ramp.elements[1].position = 0.35
    ramp.color_ramp.elements[1].color = (*lin((22, 26, 36)), 1)
    nt.links.new(ramp.outputs[0], bg.inputs['Color'])
    bg.inputs['Strength'].default_value = 0.6
    nt.links.new(bg.outputs[0], out.inputs[0])

    def light(name, kind, at, energy, colour, size=1.0, to=(0, 0, 1.2)):
        ld = bpy.data.lights.new(name, kind)
        ld.energy, ld.color = energy, colour
        if kind == 'AREA':
            ld.size = size
        if kind == 'SUN':
            ld.angle = math.radians(3)
        ob = bpy.data.objects.new(name, ld)
        sc.collection.objects.link(ob)
        ob.location = at
        d = Vector(to) - Vector(at)
        ob.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
        return ob
    light('key', 'SUN', (3, -4, 6), 3.2, (1.0, 0.93, 0.85))
    light('rim', 'AREA', (-2.5, 3.0, 2.6), 600.0, (0.55, 0.75, 1.0), size=2.0)
    light('fill', 'AREA', (-3.0, -2.0, 1.5), 120.0, (0.8, 0.85, 1.0), size=3.0)


def ground():
    """A dark deck with a faint panel grid, and a few crates ahead for scale."""
    bpy.ops.mesh.primitive_plane_add(size=60, location=(0, 0, 0))
    g = bpy.context.object
    m = bpy.data.materials.new('deck')
    m.use_nodes = True
    nt = m.node_tree
    b = nt.nodes['Principled BSDF']
    tc = nt.nodes.new('ShaderNodeTexCoord')
    br = nt.nodes.new('ShaderNodeTexBrick')
    br.inputs['Scale'].default_value = 0.8
    br.inputs['Mortar Size'].default_value = 0.01
    br.inputs['Color1'].default_value = (*lin((44, 46, 50)), 1)
    br.inputs['Color2'].default_value = (*lin((52, 54, 58)), 1)
    br.inputs['Mortar'].default_value = (*lin((20, 21, 24)), 1)
    br.offset = 0.0
    nt.links.new(tc.outputs['Object'], br.inputs['Vector'])
    nt.links.new(br.outputs['Color'], b.inputs['Base Color'])
    b.inputs['Roughness'].default_value = 0.5
    b.inputs['Metallic'].default_value = 0.4
    g.data.materials.append(m)
    crate = materials.plain('crate', lin((70, 72, 66)), metal=0.3, rough=0.6)
    stripe = glow_mat('crate.glow', (255, 150, 60), 4.0)
    for i, (x, y, s, r) in enumerate(((-1.6, -6.0, 0.9, 20), (2.2, -9.0, 1.2, -10), (-3.5, -12.0, 1.4, 35),
                                      (0.6, -15.0, 1.0, 5))):
        bpy.ops.mesh.primitive_cube_add(size=s, location=(x, y, s / 2), rotation=(0, 0, math.radians(r)))
        c = bpy.context.object
        c.data.materials.append(crate)
        bv = c.modifiers.new('bevel', 'BEVEL')
        bv.width, bv.segments = 0.03, 2
        bpy.ops.mesh.primitive_cube_add(size=1, location=(x, y, s * 0.75), rotation=(0, 0, math.radians(r)))
        st = bpy.context.object
        st.scale = (s * 1.01, s * 1.01, 0.03)
        st.data.materials.append(stripe)


def camera(at, look, lens=35.0, up=(0, 0, 1), clip=0.05):
    """The scene's camera at `at`, looking at `look`."""
    sc = bpy.context.scene
    cd = bpy.data.cameras.new('shot')
    cd.lens, cd.clip_start, cd.clip_end = lens, clip, 200.0
    cam = bpy.data.objects.new('shot', cd)
    sc.collection.objects.link(cam)
    at, look, up = Vector(at), Vector(look), Vector(up)
    f = (look - at).normalized()
    r = f.cross(up).normalized()
    u = r.cross(f)
    cam.matrix_world = Matrix((
        (r.x, u.x, -f.x, at.x), (r.y, u.y, -f.y, at.y), (r.z, u.z, -f.z, at.z), (0, 0, 0, 1)))
    sc.camera = cam
    return cam


def shoot(path, size=(1280, 800), samples=64):
    """Render the scene's camera to `path`, a PNG, and take the camera away."""
    sc = bpy.context.scene
    sc.render.resolution_x, sc.render.resolution_y = size
    sc.render.resolution_percentage = 100
    sc.render.border_min_x, sc.render.border_max_x = 0, 1
    sc.render.border_min_y, sc.render.border_max_y = 0, 1
    sc.render.use_border = False
    sc.cycles.samples = samples
    sc.cycles.use_denoising = True
    sc.render.image_settings.file_format = 'PNG'
    sc.render.image_settings.color_mode = 'RGB'
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    bpy.data.objects.remove(sc.camera, do_unlink=True)
