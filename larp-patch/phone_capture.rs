//! Opt-in raw RGBA pairs from the phone RT. No waiting for GPU or disk on the title thread.
use super::*;
use crate::barriers::{ACCESS_COPY_SOURCE, LAYOUT_COPY_SOURCE};
use std::sync::atomic::AtomicUsize;
use windows::Win32::Graphics::Direct3D12::*;

const BYTES: usize = 512 * 1024 * 4;
const LIMIT: u32 = 120;
static POOL: OnceLock<Vec<Slot>> = OnceLock::new();
static PENDING: AtomicUsize = AtomicUsize::new(0);
static NEXT: AtomicU64 = AtomicU64::new(1);

pub(super) struct Slot {
    back: ID3D12Resource,
    fence: ID3D12Fence,
    ptr: usize,
    // 0 free, 1 reserved, otherwise the command list awaiting submission.
    owner: AtomicUsize,
    info: Mutex<Option<(u64, PathBuf)>>,
}
#[derive(Default)]
pub(super) struct Request {
    dir: PathBuf,
    remaining: u32,
    skipped: u32,
}

fn count(text: &str) -> Option<u32> {
    text.trim().parse().ok().filter(|&n| n <= LIMIT)
}
impl Request {
    pub(super) fn poll(&mut self, config: &Path) {
        let file = config.with_file_name("phone-capture.request");
        if !file.metadata().is_ok_and(|m| m.is_file() && m.len() <= 32) {
            return;
        }
        let Ok(text) = fs::read_to_string(&file) else {
            return;
        };
        if fs::remove_file(&file).is_err() {
            return;
        }
        let Some(n) = count(&text) else {
            tracing::warn!("phone-capture.request: expected 0..=120");
            return;
        };
        self.remaining = 0;
        if n == 0 {
            return;
        }
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let dir = config
            .with_file_name("phone-captures")
            .join(format!("{stamp}-{}", std::process::id()));
        if let Err(e) = fs::create_dir_all(&dir) {
            tracing::warn!("phone capture: {e}");
            return;
        }
        tracing::info!("phone capture: {n} pairs -> {}", dir.display());
        *self = Self {
            dir,
            remaining: n,
            skipped: 0,
        };
    }
    pub(super) fn begin(
        &mut self,
        list: &ID3D12GraphicsCommandList7,
        res: &ID3D12Resource,
        t: &Texture,
        desc: &D3D12_RESOURCE_DESC,
    ) -> Option<&'static Slot> {
        if self.remaining == 0
            || (desc.Width, desc.Height) != (512, 1024)
            || !matches!(
                desc.Format,
                DXGI_FORMAT_R8G8B8A8_UNORM
                    | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
                    | DXGI_FORMAT_R8G8B8A8_TYPELESS
            )
            || unsafe { list.GetType() } != D3D12_COMMAND_LIST_TYPE_DIRECT
        {
            return None;
        }
        let host = crate::host::host()?;
        let slots = POOL.get_or_init(|| (0..6).filter_map(|_| slot(&host.device)).collect());
        let Some(s) = slots.iter().find(|s| {
            s.owner
                .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Relaxed)
                .is_ok()
        }) else {
            self.skipped += 1;
            return None;
        };
        self.remaining -= 1;
        let seq = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = self.dir.join(format!(
            "{seq:06}-frame-{:06}-skip-{}",
            crate::queue::presented(),
            self.skipped
        ));
        *s.info.lock().unwrap() = Some((seq, path));
        copy(s, list, res, t, 0);
        Some(s)
    }
}
fn slot(device: &ID3D12Device) -> Option<Slot> {
    let mut back: Option<ID3D12Resource> = None;
    let mut ptr = std::ptr::null_mut();
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: (2 * BYTES) as u64,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    // SAFETY: process-lifetime readback resources; CPU only reads completed slots.
    unsafe {
        device
            .CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES {
                    Type: D3D12_HEAP_TYPE_READBACK,
                    CreationNodeMask: 1,
                    VisibleNodeMask: 1,
                    ..Default::default()
                },
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_COPY_DEST,
                None,
                &mut back,
            )
            .ok()?;
        let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).ok()?;
        let back = back?;
        back.Map(0, None, Some(&mut ptr)).ok()?;
        if ptr.is_null() {
            return None;
        }
        Some(Slot {
            back,
            fence,
            ptr: ptr as usize,
            owner: 0.into(),
            info: Mutex::default(),
        })
    }
}

fn copy(
    s: &Slot,
    list: &ID3D12GraphicsCommandList7,
    res: &ID3D12Resource,
    t: &Texture,
    offset: u64,
) {
    let barrier = |sync, access, layout| Texture {
        sync,
        access,
        layout,
        resource: t.resource,
        sub: [0; 6],
        flags: 0,
    };
    // SAFETY: command list/resource borrowed during recording; the pool holds the destination
    //  through submission. The original resource layout is restored.
    unsafe {
        let src = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(res),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                SubresourceIndex: 0,
            },
        };
        let dst = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(&s.back),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                    Offset: offset,
                    Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                        Width: 512,
                        Height: 1024,
                        Depth: 1,
                        RowPitch: 2048,
                    },
                },
            },
        };
        record_one_texture_barrier(
            list,
            &barrier(
                [SYNC_ALL, SYNC_COPY],
                [t.access[1], ACCESS_COPY_SOURCE],
                [t.layout[1], LAYOUT_COPY_SOURCE],
            ),
        );
        list.CopyTextureRegion(&dst, 0, 0, 0, &src, None);
        record_one_texture_barrier(
            list,
            &barrier(
                [SYNC_COPY, t.sync[1]],
                [ACCESS_COPY_SOURCE, t.access[1]],
                [LAYOUT_COPY_SOURCE, t.layout[1]],
            ),
        );
    }
}
pub(super) fn end(s: &Slot, list: &ID3D12GraphicsCommandList7, res: &ID3D12Resource, t: &Texture) {
    copy(s, list, res, t, BYTES as u64);
    let Ok(cmd) = list.cast::<ID3D12CommandList>() else {
        return;
    };
    PENDING.fetch_add(1, Ordering::Release);
    s.owner.store(cmd.as_raw() as usize, Ordering::Release);
}
pub(crate) fn submitted(q: &ID3D12CommandQueue, group: &[Option<ID3D12CommandList>]) {
    if PENDING.load(Ordering::Acquire) == 0 {
        return;
    }
    let Some(slots) = POOL.get() else { return };
    for s in slots {
        let owner = s.owner.load(Ordering::Acquire);
        if owner <= 1
            || !group.iter().flatten().any(|l| l.as_raw() as usize == owner)
            || s.owner
                .compare_exchange(owner, 1, Ordering::AcqRel, Ordering::Acquire)
                .is_err()
        {
            continue;
        }
        PENDING.fetch_sub(1, Ordering::Relaxed);
        let Some((seq, path)) = s.info.lock().unwrap().take() else {
            continue;
        };
        // A failed Signal permanently retires this slot: it may still be in use.
        if unsafe { q.Signal(&s.fence, seq) }.is_err() {
            tracing::warn!("phone capture: Signal failed");
            continue;
        }
        if let Some(tx) = writer() {
            let _ = tx.send((s, seq, path));
        }
    }
}
type Work = (&'static Slot, u64, PathBuf);
fn writer() -> Option<&'static std::sync::mpsc::Sender<Work>> {
    static TX: OnceLock<Option<std::sync::mpsc::Sender<Work>>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Work>();
        std::thread::Builder::new()
            .name("phone-capture".into())
            .spawn(move || {
                for (s, seq, path) in rx {
                    loop {
                        let done = unsafe { s.fence.GetCompletedValue() };
                        if done == u64::MAX {
                            return;
                        }
                        if done >= seq {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(2));
                    }
                    // SAFETY: the fence completed both copies; the pool keeps the mapped
                    // buffer alive and no recording can reuse it before the release below.
                    let data = unsafe { std::slice::from_raw_parts(s.ptr as *const u8, 2 * BYTES) };
                    let result = fs::write(path.with_extension("before.rgba"), &data[..BYTES])
                        .and_then(|_| fs::write(path.with_extension("after.rgba"), &data[BYTES..]));
                    if let Err(e) = result {
                        tracing::warn!("phone capture: {e}")
                    }
                    s.owner.store(0, Ordering::Release);
                }
            })
            .ok()?;
        Some(tx)
    })
    .as_ref()
}
#[test]
fn phone_capture_is_bounded() {
    assert_eq!(count("0"), Some(0));
    assert_eq!(count("120\r\n"), Some(120));
    for text in ["-1", "121", "", "1/2"] {
        assert_eq!(count(text), None);
    }
}
