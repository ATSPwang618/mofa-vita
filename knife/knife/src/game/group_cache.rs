//! Exact memoization of fully cleared group producer surfaces. This does not
//! flatten blends or change the saved group opacity: the original composite
//! samples the same RGBA8 pixels, including their intermediate rounding.

use std::{collections::HashSet, sync::{Arc, Weak}};
#[cfg(not(test))]
use knife_render::{CommandEncoder, GpuTexture, Quad, RenderTarget, Renderer, TexRef};
#[cfg(test)]
use crate::vita::{CommandEncoder, GpuTexture, Quad, RenderTarget, Renderer, TexRef};
use knife_perf::{Gauge, Metric, memory_budget};

const MAX_IDLE_FRAMES: u64 = 180;
const ALLOCATION_SPARE: usize = 1024 * 1024;

struct Entry {
    key: Vec<u64>,
    dependencies: Vec<Weak<GpuTexture>>,
    target: RenderTarget,
    version: (usize, u64),
    bytes: usize,
    last_use: u64,
    last_frame: u64,
    effect_draws: usize,
}

#[derive(Default)]
pub(super) struct Cache {
    entries: Vec<Entry>,
    clock: u64,
    frame: u64,
    retained: HashSet<usize>,
    spares: Vec<(usize, RenderTarget, usize)>,
}

fn clone_target(t: &RenderTarget) -> RenderTarget { RenderTarget { tex: t.tex.clone() } }
fn identity(t: &RenderTarget) -> usize { t.tex.render_identity().0 }

impl Cache {
    pub(super) fn bytes(&self) -> usize {
        self.entries.iter().map(|e| e.bytes).sum::<usize>()
            + self.spares.iter().map(|s| s.2).sum::<usize>()
    }

    fn publish_bytes(&self) {
        knife_perf::gauge_set(Gauge::GroupCacheBytes, self.bytes() as u64);
    }

    fn remove(&mut self, index: usize) -> Entry {
        let e = self.entries.swap_remove(index);
        knife_perf::add(Metric::GroupCacheEvict, e.bytes as u64, 0);
        e
    }

    /// Dropping cache owners does not invalidate an already recorded command:
    /// CommandEncoder and the current persistent pair retain their own owners.
    /// Native retirement fences the final GPU reader once the final owner drops.
    pub(super) fn trim(&mut self, keep_bytes: usize) {
        while self.bytes() > keep_bytes {
            let Some(index) = self.entries.iter().enumerate()
                .filter(|(_, e)| !self.retained.contains(&identity(&e.target)))
                .min_by_key(|(_, e)| e.last_use)
                .map(|(i, _)| i) else { break };
            self.remove(index);
        }
        self.publish_bytes();
    }

    pub(super) fn clear(&mut self) { self.trim(0); }

    pub(super) fn begin_frame(&mut self) {
        self.finish_retained();
        self.frame = self.frame.saturating_add(1);
        for i in (0..self.entries.len()).rev() {
            let e = &self.entries[i];
            if self.frame.saturating_sub(e.last_frame) > MAX_IDLE_FRAMES
                || e.version != e.target.tex.render_identity()
                || e.dependencies.iter().any(|d| d.upgrade().is_none())
            {
                self.remove(i);
            }
        }
        self.publish_bytes();
    }

    pub(super) fn owns_texture(&self, tex: &TexRef) -> bool {
        let id = tex.render_identity().0;
        self.entries.iter().any(|e| identity(&e.target) == id)
    }

    fn key(pair: &[RenderTarget; 2], kind: usize, quads: &[Quad], clip: Option<[u32; 4]>,
        opaque: bool) -> Vec<u64> {
        let physical = pair[kind].tex.physical_size();
        let mut key = vec![kind as u64, u64::from(pair[kind].tex.width),
            u64::from(pair[kind].tex.height), u64::from(physical[0]),
            u64::from(physical[1]), if opaque { u64::MAX } else { quads.len() as u64 }];
        if opaque { return key; }
        key.extend(clip.unwrap_or([0; 4]).map(u64::from));
        for q in quads {
            let input = q.render_key(); key.push(input.len() as u64); key.extend(input);
        }
        key
    }

    /// Reserve every needed owner before recording a producer. A refused
    /// optional allocation leaves the original group stream recordable.
    /// Retained output surfaces use the same six-entry/12-MiB cache allowance.
    pub(super) fn prepare_retained(&mut self, r: &Renderer, enc: &CommandEncoder,
        pair: &[RenderTarget; 2], producers: &[[Vec<Quad>; 2]], upcoming: &[Quad],
        clips: &[Option<[u32; 4]>], opaque_masks: &[bool]) -> Option<Vec<[Vec<u64>; 2]>>
    {
        self.finish_retained();
        if pair[0].tex.physical_size() != pair[1].tex.physical_size()
            || pair[0].tex.width != pair[1].tex.width || pair[0].tex.height != pair[1].tex.height {
            return None;
        }
        let keys: Vec<_> = producers.iter().zip(clips).zip(opaque_masks)
            .map(|((group, clip), &opaque)| [
                Self::key(pair, 0, &group[0], *clip, false),
                Self::key(pair, 1, &group[1], None, opaque),
            ]).collect();
        let mut unique: [Vec<&Vec<u64>>; 2] = [Vec::new(), Vec::new()];
        for pair in &keys {
            for (k, key) in pair.iter().enumerate() {
                if !unique[k].contains(&key) { unique[k].push(key); }
            }
        }
        let needed = unique.iter().map(Vec::len).sum::<usize>();
        let bytes = r.vita_target_allocation_bytes(&pair[0]).ok()?;
        if needed > memory_budget::GPU_GROUP_ENTRIES
            || needed.checked_mul(bytes).is_none_or(|n| n > memory_budget::GPU_GROUP_BYTES) {
            return None;
        }
        let available = |entries: &[Entry], k: usize| {
            let mut ids = HashSet::new(); ids.insert(identity(&pair[k]));
            for e in entries.iter().filter(|e| e.key[0] == k as u64) {
                ids.insert(identity(&e.target));
            }
            ids.len()
        };
        let uncached = pair.each_ref().map(|target| !self.owns_texture(&target.tex));
        let uncached_count = uncached.iter().filter(|&&is_uncached| is_uncached).count();
        // Make room in the existing budget, preferring obsolete result keys.
        loop {
            let missing = (0..2).map(|k| unique[k].len().saturating_sub(available(&self.entries, k)))
                .sum::<usize>();
            let reserved = missing + uncached_count;
            if self.entries.len() + reserved <= memory_budget::GPU_GROUP_ENTRIES
                && self.bytes() + reserved * bytes <= memory_budget::GPU_GROUP_BYTES { break; }
            let victim = self.entries.iter().enumerate().filter(|(_, e)| {
                let k = e.key[0] as usize;
                identity(&e.target) != identity(&pair[k])
                    && available(&self.entries, k) > unique[k].len()
            }).min_by_key(|(_, e)| (unique[e.key[0] as usize].contains(&&e.key), e.last_use))
                .map(|(i, _)| i);
            let victim = victim?;
            self.remove(victim);
        }
        for k in 0..2 {
            let missing = unique[k].len().saturating_sub(available(&self.entries, k));
            // A cache hit can replace the persistent pair before a later miss.
            // Keep every uncached target counted by preflight available to that miss.
            if uncached[k] {
                self.spares.push((k, clone_target(&pair[k]), bytes));
            }
            for _ in 0..missing {
                if !r.vita_prepare_cache_allocation(enc, upcoming, bytes).unwrap_or(false) {
                    self.finish_retained(); return None;
                }
                let Ok(target) = r.try_create_scene_target(pair[k].tex.width, pair[k].tex.height,
                    if k == 0 { "group pixel" } else { "group mask" }) else {
                    self.finish_retained(); return None;
                };
                if target.tex.physical_size() != pair[k].tex.physical_size() {
                    self.finish_retained(); return None;
                }
                self.spares.push((k, target, bytes));
            }
        }
        self.publish_bytes();
        Some(keys)
    }

    pub(super) fn retain_pair(&mut self, pair: &[RenderTarget; 2]) {
        for target in pair { self.retained.insert(identity(target)); }
    }

    pub(super) fn finish_retained(&mut self) {
        self.retained.clear(); self.spares.clear(); self.publish_bytes();
    }

    fn invalidate(&mut self, id: usize) {
        for i in (0..self.entries.len()).rev() {
            if identity(&self.entries[i].target) == id { self.remove(i); }
        }
    }

    /// A no-clear write inherits the persistent pair and must execute against
    /// that exact surface. It invalidates an immutable cached result before
    /// mutation. Only full clears can replace a surface without copying it.
    pub(super) fn draw(&mut self, r: &mut Renderer, enc: &mut CommandEncoder,
        pair: &mut [RenderTarget; 2], kind: usize, fresh: bool, quads: &[Quad], allowed: bool)
    {
        self.draw_with_clip(r, enc, pair, kind, fresh, quads, allowed, None, false, None);
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_with_clip(&mut self, r: &mut Renderer, enc: &mut CommandEncoder,
        pair: &mut [RenderTarget; 2], kind: usize, fresh: bool, quads: &[Quad], allowed: bool,
        clip: Option<[u32; 4]>, opaque: bool, key: Option<Vec<u64>>)
    {
        self.clock = self.clock.saturating_add(1);
        if !fresh || !allowed {
            knife_perf::add(Metric::GroupCacheBypass, 0, quads.len() as u64);
            self.invalidate(identity(&pair[kind]));
            r.draw(enc, &pair[kind], fresh.then_some([0.0; 4]), quads);
            self.publish_bytes();
            return;
        }
        let batched = key.is_some();
        let key = key.unwrap_or_else(|| Self::key(pair, kind, quads, clip, opaque));
        if let Some(e) = self.entries.iter_mut().find(|e| e.key == key
            && e.version == e.target.tex.render_identity()
            && e.dependencies.iter().all(|d| d.upgrade().is_some()))
        {
            e.last_use = self.clock;
            e.last_frame = self.frame;
            pair[kind] = clone_target(&e.target);
            knife_perf::add(Metric::GroupCacheHit, e.bytes as u64, kind as u64);
            knife_perf::add(Metric::GroupCacheDrawSaved, e.bytes as u64, e.effect_draws as u64);
            if opaque { knife_perf::add(Metric::GroupOpaqueMask, 0, 1); }
            return;
        }
        knife_perf::add(Metric::GroupCacheMiss, 0, kind as u64);
        // Query the native charge: non-pool A/B profiles round to 256 KiB,
        // whereas the default pool rounds to 64 bytes. Never budget payload only.
        let Ok(bytes) = r.vita_target_allocation_bytes(&pair[kind]) else {
            self.invalidate(identity(&pair[kind]));
            r.draw(enc, &pair[kind], Some([0.0; 4]), quads);
            self.publish_bytes();
            return;
        };
        let current = identity(&pair[kind]);
        let other = identity(&pair[1 - kind]);
        let mut replacement = None;
        if batched || self.entries.iter().any(|e| identity(&e.target) == current) {
            // Preserve a previous result only within the shared bounded cache.
            // Under pressure recycle an existing owner rather than upload/copy.
            let room = self.entries.len() < memory_budget::GPU_GROUP_ENTRIES
                && self.bytes().saturating_add(bytes) <= memory_budget::GPU_GROUP_BYTES;
            if let Some(index) = self.spares.iter().position(|s| s.0 == kind) {
                replacement = Some(self.spares.swap_remove(index).1);
            } else if !batched && room
                && r.vita_cache_headroom().is_ok_and(|n| n >= bytes + ALLOCATION_SPARE) {
                replacement = r.try_create_scene_target(pair[kind].tex.width,
                    pair[kind].tex.height, if kind == 0 { "group pixel" } else { "group mask" }).ok();
            }
            if replacement.is_none() {
                if let Some(index) = self.entries.iter().enumerate()
                    .filter(|(_, e)| identity(&e.target) != other
                        && !self.retained.contains(&identity(&e.target))
                        && (!batched || e.key[0] == kind as u64))
                    .min_by_key(|(_, e)| e.last_use).map(|(i, _)| i)
                {
                    replacement = Some(self.remove(index).target);
                }
            }
        }
        assert!(!self.retained.contains(&current) || replacement.is_some(),
            "preflight reserved every retained group owner");
        if let Some(target) = replacement { pair[kind] = target; }
        self.invalidate(identity(&pair[kind]));
        let effect_draws = if opaque {
            // The stage consumes only the mask alpha. A materialized all-one
            // alpha surface also preserves inherited alpha on later writes.
            r.draw(enc, &pair[kind], Some([1.; 4]), &[]);
            knife_perf::add(Metric::GroupOpaqueMask, 0, 0);
            0
        } else {
            r.try_draw_group_cached_producer(enc, &pair[kind], quads, clip)
                .expect("recording cached group producer")
        };
        // No extra copy: this exact freshly rendered surface becomes the entry.
        // Weak sources reject pointer reuse without pinning obsolete animations.
        let dependencies = (if opaque { &[][..] } else { quads }).iter().flat_map(|q| std::iter::once(Arc::downgrade(&q.tex))
            .chain(q.rule.as_ref().map(|m| Arc::downgrade(&m.tex)))).collect();
        self.entries.push(Entry { key, dependencies, target: clone_target(&pair[kind]),
            version: pair[kind].tex.render_identity(), bytes, last_use: self.clock,
            last_frame: self.frame, effect_draws });
        self.trim(memory_budget::GPU_GROUP_BYTES);
        while self.entries.len() > memory_budget::GPU_GROUP_ENTRIES {
            let index = self.entries.iter().enumerate()
                .filter(|(_, e)| !self.retained.contains(&identity(&e.target)))
                .min_by_key(|(_, e)| e.last_use)
                .map(|(i, _)| i).unwrap();
            self.remove(index);
        }
        self.publish_bytes();
    }
}
