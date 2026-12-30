//! Pasa sa buong screen para sa alon ng pagsabog. Gaya ng `FullscreenMaterial` ng Bevy, pero may depth:
//! ang nasa harap ng alon ay hindi nababaluktot.
use bevy::asset::AssetServer;
use bevy::core_pipeline::{Core3d, Core3dSystems, FullscreenShader};
use bevy::ecs::query::QueryItem;
use bevy::prelude::*;
use crate::ganda::Pasa;
use bevy::render::extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin};
use bevy::render::render_resource::binding_types::{sampler, texture_2d, texture_depth_2d, uniform_buffer};
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::view::{ExtractedView, ViewDepthStencilTexture, ViewTarget};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use std::collections::HashMap;

/// Mga alon ngayon; nakakabit lang sa camera habang mayroon.
#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(bevy::render::RenderApp)]
pub struct Alon {
    /// Posisyon ng camera; w = ilan ang pagsabog.
    pub eye: Vec4,
    /// Kanan at taas ng camera, pinarami sa lawak ng tanaw; `up.w` = near ng camera.
    pub right: Vec4,
    pub up: Vec4,
    /// Harap; w = oras.
    pub fwd: Vec4,
    pub at: [Vec4; 4],
    pub k: [Vec4; 4],
}
#[derive(Resource)]
struct Pipe {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    desc: RenderPipelineDescriptor,
    made: HashMap<TextureFormat, CachedRenderPipelineId>,
}
#[derive(Component)]
struct PipeId(CachedRenderPipelineId);

pub struct ShockwavePlugin;
impl Plugin for ShockwavePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((ExtractComponentPlugin::<Alon>::default(), UniformComponentPlugin::<Alon>::default()));
        if let Some(r) = app.get_sub_app_mut(RenderApp) {
            r.add_systems(RenderStartup, begin).add_systems(Render, prepare.in_set(RenderSystems::Prepare)).add_systems(Core3d, if crate::ganda::luma() { draw.in_set(Core3dSystems::EarlyPostProcess) } else { draw.in_set(Core3dSystems::EarlyPostProcess).in_set(Pasa::Alon).after(Pasa::Linis).after(Core3dSystems::MainPass).before(Core3dSystems::PostProcess) });
        }
    }
}
fn begin(mut commands: Commands, dev: Res<RenderDevice>, server: Res<AssetServer>, tri: Res<FullscreenShader>) {
    let layout = BindGroupLayoutDescriptor::new(
        "shockwave",
        &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (texture_2d(TextureSampleType::Float { filterable: true }), sampler(SamplerBindingType::Filtering), uniform_buffer::<Alon>(true), texture_depth_2d())),
    );
    let desc = RenderPipelineDescriptor {
        label: Some("shockwave".into()),
        layout: vec![layout.clone()],
        vertex: tri.to_vertex_state(),
        fragment: Some(FragmentState { shader: server.load("shaders/shockwave.wesl"), targets: vec![], ..default() }),
        ..default()
    };
    let sampler = dev.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() });
    commands.insert_resource(Pipe { layout, sampler, desc, made: HashMap::new() });
}
fn prepare(mut commands: Commands, cache: Res<PipelineCache>, pipe: Option<ResMut<Pipe>>, views: Query<(Entity, &ExtractedView), With<Alon>>) {
    let Some(mut pipe) = pipe else { return };
    let pipe = &mut *pipe;
    for (e, v) in &views {
        let id = *pipe.made.entry(v.target_format).or_insert_with(|| {
            let mut d = pipe.desc.clone();
            if let Some(f) = &mut d.fragment {
                f.targets = vec![Some(ColorTargetState { format: v.target_format, blend: None, write_mask: ColorWrites::ALL })];
            }
            cache.queue_render_pipeline(d)
        });
        commands.entity(e).insert(PipeId(id));
    }
}
type Tanaw = (&'static ViewTarget, &'static DynamicUniformIndex<Alon>, &'static PipeId, &'static ViewDepthStencilTexture, &'static Alon);
fn draw(view: ViewQuery<Tanaw>, pipe: Option<Res<Pipe>>, cache: Res<PipelineCache>, uniforms: Res<ComponentUniforms<Alon>>, mut ctx: RenderContext) {
    let (target, index, id, depth, a): QueryItem<Tanaw> = view.into_inner();
    let Some(pipe) = pipe else { return };
    if a.eye.w < 0.5 {
        return;
    }
    let (Some(p), Some(u), Some(depth)) = (cache.get_render_pipeline(id.0), uniforms.uniforms().binding(), depth.attachment.depth_stencil_views().depth_only_view()) else { return };
    let post = target.post_process_write();
    let group = ctx.render_device().create_bind_group("shockwave", &cache.get_bind_group_layout(&pipe.layout), &BindGroupEntries::sequential((post.source, &pipe.sampler, u, depth)));
    let mut pass = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
        label: Some("shockwave"),
        color_attachments: &[Some(RenderPassColorAttachment { view: post.destination, depth_slice: None, resolve_target: None, ops: Operations::default() })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(p);
    pass.set_bind_group(0, &group, &[index.index()]);
    pass.draw(0..3, 0..1);
}
