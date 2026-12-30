//! Same-list native phone classification. No CPU readback or frame delay.
use super::*;
use crate::{
    barriers::{ACCESS_COPY_SOURCE, LAYOUT_COPY_SOURCE},
    host,
};
use std::sync::OnceLock;
use windows::Win32::Graphics::Direct3D12::*;

const SOURCE: &str = r#"
// Native 512x1024 RGBA8 grid. Each pair is a byte offset and packed RGB.
// The first 8 predicate bytes are consumed by D3D12. Byte 8 tracks the opening clear.
ByteAddressBuffer pixels : register(t0);
RWByteAddressBuffer predicate : register(u0);
static const uint2 points[126] = {
    uint2(811408,0xdaa61a), uint2(811504,0xffffff), uint2(811312,0xffffff),
    uint2(860560,0xffffff), uint2(762256,0xd3ba27), uint2(778576,0xd5b928),
    uint2(844240,0xffffff), uint2(778704,0xdebf4b), uint2(844112,0xffffff),
    uint2(811824,0xcde822), uint2(811920,0x000000), uint2(811728,0x000000),
    uint2(860976,0x222706), uint2(762672,0xcde822), uint2(778992,0x000000),
    uint2(844656,0x000000), uint2(779120,0x000000), uint2(844528,0x000000),
    uint2(812240,0x40221a), uint2(812336,0x40221a), uint2(812144,0x40221a),
    uint2(861392,0x40221a), uint2(763088,0xffffff), uint2(779408,0x40221a),
    uint2(845072,0x40221a), uint2(779536,0x40221a), uint2(844944,0x7342a8),
    uint2(812688,0x66af36), uint2(812784,0x418f0e), uint2(812592,0x54a222),
    uint2(861840,0x4a9718), uint2(763536,0x56a224), uint2(779856,0x5ca62b),
    uint2(845520,0x449211), uint2(779984,0x4a9718), uint2(845392,0x55a024),
    uint2(1040784,0xffffff), uint2(1040880,0x1f1e1f), uint2(1040688,0x181818),
    uint2(1089936,0x292829), uint2(991632,0x272627), uint2(1007952,0x292829),
    uint2(1073616,0xffffff), uint2(1008080,0x262526), uint2(1073488,0xffffff),
    uint2(1041200,0xd31e6e), uint2(1041296,0xd31e6e), uint2(1041104,0xd31e6e),
    uint2(1090352,0xffffff), uint2(992048,0xd31e6e), uint2(1008368,0xd31e6e),
    uint2(1074032,0xf0b2ce), uint2(1008496,0xd31e6e), uint2(1073904,0xd11a67),
    uint2(1041616,0xb49028), uint2(1041712,0xcde822), uint2(1041520,0x6b4f21),
    uint2(1090768,0xa21d41), uint2(992464,0x8f0d30), uint2(1008784,0x874c92),
    uint2(1074448,0xff7098), uint2(1008912,0xbd0839), uint2(1074320,0xa63d59),
    uint2(1042064,0xf6fcfa), uint2(1042160,0xd2d2d2), uint2(1041968,0x2fc6f0),
    uint2(1091216,0xede9de), uint2(992912,0xdfdfdf), uint2(1009232,0xc56997),
    uint2(1074896,0xd9d9d9), uint2(1009360,0xd8d8d8), uint2(1074768,0x546af9),
    uint2(1286544,0xffffff), uint2(1286640,0x3bbde8), uint2(1286448,0x1d74e2),
    uint2(1335696,0x1c77e1), uint2(1237392,0xffffff), uint2(1253712,0xa3d5ef),
    uint2(1319376,0xffffff), uint2(1253840,0xffffff), uint2(1319248,0xc5daf8),
    uint2(1286960,0xffffff), uint2(1287056,0x0505d3), uint2(1286864,0x0505d3),
    uint2(1336112,0x0505d3), uint2(1237808,0x0202d2), uint2(1254128,0x0505d3),
    uint2(1319792,0xc6c6f4), uint2(1254256,0xffffff), uint2(1319664,0x0505d3),
    uint2(1287376,0xf7f1cf), uint2(1287472,0xe7ad03), uint2(1287280,0xd6a509),
    uint2(1336528,0xcf9e03), uint2(1238224,0xe9bc00), uint2(1254544,0x50b6fe),
    uint2(1320208,0xfefbf3), uint2(1254672,0xe9b900), uint2(1320080,0xffffff),
    uint2(1287824,0x4c2931), uint2(1287920,0x4c2931), uint2(1287728,0x9356ff),
    uint2(1336976,0x4c2931), uint2(1238672,0x8f54f5), uint2(1254992,0x9256fd),
    uint2(1320656,0x4c2931), uint2(1255120,0x4c2931), uint2(1320528,0x4c2931),
    uint2(1532304,0xda87a2), uint2(1532400,0x9c58e3), uint2(1532208,0xf4a57c),
    uint2(1581456,0xffffff), uint2(1483152,0xffffff), uint2(1499472,0xffffff),
    uint2(1565136,0xc86cee), uint2(1499600,0xffffff), uint2(1565008,0xfea0b3),
    uint2(1532720,0x868486), uint2(1532816,0x868486), uint2(1532624,0x868486),
    uint2(1581872,0x868486), uint2(1483568,0xffffff), uint2(1499888,0x868486),
    uint2(1565552,0x888888), uint2(1500016,0xffffff), uint2(1565424,0x868486)
};
// Unobscured home margins persist while icon outlines load and the grid
// fades away. Include the card boundary and bottom edge to exclude detail views.
static const uint2 surround[12] = {
    uint2(630928, 0x9a7c81), uint2(599856, 0xb2957b), uint2(1466608, 0x847d55),
    uint2(1582576, 0x767563), uint2(1826928, 0x949652), uint2(1828656, 0x84827b),
    uint2(2024464, 0x7b7a65), uint2(2040400, 0x797d63), uint2(2057232, 0x7b7c65),
    uint2(385136, 0x896d7b), uint2(419568, 0x63564e), uint2(993040, 0x847d5d)
};
groupshared uint hits, different, margins;
int3 rgb(uint v) { return int3(v & 255, (v >> 8) & 255, (v >> 16) & 255); }
[numthreads(128,1,1)]
void main(uint lane : SV_GroupIndex) {
    if (lane == 0) { hits = 0; different = 0; margins = 0; }
    GroupMemoryBarrierWithGroupSync();
    uint first = pixels.Load(0);
    // The phone material shows its keypad through a transparent surface.
    // Verify the entire clear, including alpha, so a tiny glyph on black
    // never counts as a clear. Ordinary frames exit on the first mismatch.
    if (first == 0 || first == 0xff000000u) {
        [loop] for (uint offset = lane * 16; offset < 512 * 1024 * 4; offset += 128 * 16) {
            if (any(pixels.Load4(offset) != first)) {
                InterlockedOr(different, 1);
                break;
            }
        }
    }
    if (lane < 12) {
        uint2 edge = surround[lane];
        if (all(abs(rgb(pixels.Load(edge.x)) - rgb(edge.y)) <= 4))
            InterlockedAdd(margins, 1);
    }
    if (lane < 126) {
        uint2 pt = points[lane];
        if (all(abs(rgb(pixels.Load(pt.x)) - rgb(pt.y)) <= 34))
            InterlockedAdd(hits, 1);
    }
    GroupMemoryBarrierWithGroupSync();
    if (lane == 0) {
        // Only the opaque black immediately following a transparent clear
        // belongs to unlock. Any content ends this sequence, even within
        // the same title frame. Never carry it across a native app screen.
        bool opening = different == 0 && (first == 0 ||
            (first == 0xff000000u && predicate.Load(8) == 1u));
        bool replace = hits >= 82 || margins == 12 || opening;
        predicate.Store4(0, uint4(replace ? 1u : 0u, 0u, opening ? 1u : 0u, 0u));
    }
}
"#;

struct Pass {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
    scratch: ID3D12Resource,
    decision: ID3D12Resource,
}

fn buffer(
    device: &ID3D12Device,
    size: u64,
    flags: D3D12_RESOURCE_FLAGS,
) -> windows::core::Result<ID3D12Resource> {
    let heap = D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_DEFAULT,
        CreationNodeMask: 1,
        VisibleNodeMask: 1,
        ..Default::default()
    };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: flags,
        ..Default::default()
    };
    let mut res = None;
    unsafe {
        device.CreateCommittedResource(
            &heap,
            D3D12_HEAP_FLAG_NONE,
            &desc,
            D3D12_RESOURCE_STATE_COMMON,
            None,
            &mut res,
        )?;
    }
    res.ok_or_else(windows::core::Error::empty)
}

fn create(device: &ID3D12Device) -> windows::core::Result<Pass> {
    let root = host::root_signature_from_params(
        device,
        &[
            host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_SRV, 0),
            host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 0),
        ],
    )?;
    let pso = crate::indirect::compile_pipeline(device, &root, SOURCE)?;
    Ok(Pass {
        root,
        pso,
        scratch: buffer(device, 512 * 1024 * 4, D3D12_RESOURCE_FLAG_NONE)?,
        decision: buffer(device, 16, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)?,
    })
}

type Usage = (D3D12_BARRIER_SYNC, D3D12_BARRIER_ACCESS);
const READ: Usage = (
    D3D12_BARRIER_SYNC_COMPUTE_SHADING,
    D3D12_BARRIER_ACCESS_SHADER_RESOURCE,
);
const WRITE: Usage = (
    D3D12_BARRIER_SYNC_COMPUTE_SHADING,
    D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
);
const COPY: Usage = (D3D12_BARRIER_SYNC_COPY, D3D12_BARRIER_ACCESS_COPY_DEST);
const TEST: Usage = (
    D3D12_BARRIER_SYNC_EXECUTE_INDIRECT,
    D3D12_BARRIER_ACCESS_INDIRECT_ARGUMENT,
);
fn transition(cmd: &ID3D12GraphicsCommandList7, res: &ID3D12Resource, from: Usage, to: Usage) {
    // Borrowed resource. The pass owns it across all direct queue submissions.
    unsafe {
        let barrier = D3D12_BUFFER_BARRIER {
            SyncBefore: from.0,
            SyncAfter: to.0,
            AccessBefore: from.1,
            AccessAfter: to.1,
            pResource: std::mem::transmute_copy(res),
            Offset: 0,
            Size: u64::MAX,
        };
        cmd.Barrier(&[D3D12_BARRIER_GROUP {
            Type: D3D12_BARRIER_TYPE_BUFFER,
            NumBarriers: 1,
            Anonymous: D3D12_BARRIER_GROUP_0 {
                pBufferBarriers: &barrier,
            },
        }]);
    }
}

pub(super) fn copy_if_home(
    list: &host::HostList,
    device: &ID3D12Device,
    to_copy: &Texture,
    dst: &D3D12_TEXTURE_COPY_LOCATION,
    src: &D3D12_TEXTURE_COPY_LOCATION,
    fp: &D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
) -> bool {
    let cmd = &list.list7;
    let f = fp.Footprint;
    if (f.Width, f.Height, f.RowPitch, f.Format) != (512, 1024, 2048, DXGI_FORMAT_R8G8B8A8_UNORM)
        || unsafe { cmd.GetType() } != D3D12_COMMAND_LIST_TYPE_DIRECT
    {
        return false;
    }
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    let Some(pass) = PASS.get_or_init(|| {
        create(device)
            .map_err(|e| tracing::error!("Vice Phone GPU: {e}"))
            .ok()
    }) else {
        return false;
    };
    list.leave_mesh();
    let read = Texture {
        access: [to_copy.access[0], ACCESS_COPY_SOURCE],
        layout: [to_copy.layout[0], LAYOUT_COPY_SOURCE],
        ..*to_copy
    };
    let write = Texture {
        sync: [SYNC_COPY, SYNC_COPY],
        access: [ACCESS_COPY_SOURCE, ACCESS_COPY_DEST],
        layout: [LAYOUT_COPY_SOURCE, LAYOUT_COPY_DEST],
        ..*to_copy
    };
    record_one_texture_barrier(cmd, &read);
    transition(cmd, &pass.scratch, READ, COPY);
    transition(cmd, &pass.decision, TEST, WRITE);
    // Copy the original subresource before any replacement. The same direct
    // queue consumes this decision before another list can reuse the buffers.
    unsafe {
        let temp = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(&pass.scratch),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: *fp,
            },
        };
        cmd.CopyTextureRegion(&temp, 0, 0, 0, dst, None);
        transition(cmd, &pass.scratch, COPY, READ);
        cmd.SetComputeRootSignature(&pass.root);
        cmd.SetPipelineState(&pass.pso);
        cmd.SetComputeRootShaderResourceView(0, pass.scratch.GetGPUVirtualAddress());
        cmd.SetComputeRootUnorderedAccessView(1, pass.decision.GetGPUVirtualAddress());
        cmd.Dispatch(1, 1, 1);
        transition(cmd, &pass.decision, WRITE, TEST);
        record_one_texture_barrier(cmd, &write);
        // EQUAL_ZERO suppresses the copy on a zero vote.
        cmd.SetPredication(&pass.decision, 0, D3D12_PREDICATION_OP_EQUAL_ZERO);
        cmd.CopyTextureRegion(dst, 0, 0, 0, src, None);
        cmd.SetPredication(None, 0, D3D12_PREDICATION_OP_EQUAL_ZERO);
    }
    list.internal_pass_bound();
    true
}

#[test]
fn compile_phone_home_shader() {
    use windows::core::s;
    host::compile(SOURCE, s!("main"), s!("cs_5_1")).unwrap();
}
