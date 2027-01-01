//! The passes with AVX2. See `plain.rs` for what they do.
use super::*;
use crate::cpu::hidden;
use crate::mem::{self, Index, load128, load256, store128, store256};
use core::arch::x86_64::*;

simd_fn! { Avx2 = "avx2,bmi1,bmi2,lzcnt,popcnt";
    /// Finds the matches of a batch, and returns where it ends. If they aren't needed, it only fills the table.
    pub(super) fn passes(known: bool, b: &Batch, base: u32, table: &mut Table, lists: &mut Lists, found: &mut Found) -> usize {
        let to = b.limit.min(b.from + BATCH);
        // A short message or the end of the input has few matches in any case. So it gets looked up like others, and says nothing
        // about the batch after it.
        let short = to - b.from < BATCH / 2;
        let step = step_for(b, lists.long && !short);
        let n = prof!(find, find(step, b, base, to, table, lists, found));
        if !known {
            let rows = prof!(compare, compare(b, n, lists, found));
            prof!(choose, choose(b.cost as u8, rows, lists, found));
            prof!(trace, trace(rows, lists));
            let long = prof!(collect, collect(b, rows, n, lists, found));
            if !short {
                lists.long = long;
            }
            count!(hits, n);
        }
        to
    }
}

/// `N` numbers from the place `at + more` in a list. `at` has to be below the largest power of two that fits in the list, so
/// taking only the bits below it changes nothing, and nothing has to be checked.
#[inline(always)]
fn part<T, const N: usize, const LEN: usize>(list: &[T; LEN], at: usize, more: usize) -> &[T; N] {
    debug_assert!(at < LEN.next_power_of_two() / 2);
    list[(at & (LEN.next_power_of_two() / 2 - 1)) + more..].first_chunk().unwrap()
}
#[inline(always)]
fn part_mut<T, const N: usize, const LEN: usize>(list: &mut [T; LEN], at: usize, more: usize) -> &mut [T; N] {
    debug_assert!(at < LEN.next_power_of_two() / 2);
    list[(at & (LEN.next_power_of_two() / 2 - 1)) + more..].first_chunk_mut().unwrap()
}

/// The same number in each byte, made in a register. If the compiler knew it, it would make a constant of 32 bytes, and even if it then
/// loads a single byte from somewhere else instead, that constant stays in the program.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[inline]
fn all8(v: u8) -> __m256i {
    _mm256_set1_epi8(hidden(v as u32) as i8)
}
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[inline]
fn all16(v: u16) -> __m256i {
    _mm256_set1_epi16(hidden(v as u32) as i16)
}
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[inline]
fn all32(v: u32) -> __m256i {
    _mm256_set1_epi32(v as i32)
}

/// Does what `plain::find` does, with two loops for so many slots at a time. One loop for everything is much slower: in this
/// way, the places in the table are known long before they are needed.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[cfg_attr(feature = "prof", inline(never))]
pub(super) fn find(
    step: usize,
    b: &Batch,
    base: u32,
    to: usize,
    table: &mut Table,
    lists: &mut Lists,
    found: &mut Found,
) -> usize {
    let (Lists { new, index, .. }, [start, _, offset]) = (lists, hits(found));
    let orders = &b.constants.orders;
    let steps = all16(step as u16);
    // Where 4 slots have the 4 bytes of up to 3 positions. If there are fewer, the last one is there again.
    let each = _mm256_broadcastsi128_si256(load128(mem::table(&[0u32, 0x0101_0101, 0x0202_0202, 0x0303_0303])));
    let places = 0x0302_0100 ^ b.strings;
    let x = _mm256_add_epi8(_mm256_mullo_epi16(each, steps), all32(places));
    let z = _mm256_add_epi8(x, all8((step - 1) as u8));
    let y = _mm256_avg_epu8(x, z); // It rounds up.
    // Where the bytes begin that get compared for each of 8 slots. The numbers 0 to 7 are the start of what leaves 16 bytes where
    // they are.
    let steps = _mm256_castsi256_si128(steps);
    let starts = _mm_mullo_epi16(_mm_cvtepu8_epi16(load128(&orders[255])), steps);
    let mut here = _mm_add_epi16(starts, _mm_set1_epi16((b.from + step - 1 - BACK) as i16));
    // The number in the table of the position after the next one of each slot's first one
    let mut third = _mm256_add_epi32(_mm256_cvtepu16_epi32(here), all32(base.wrapping_add((BACK + 3 - step) as u32)));
    let mut before = _mm_setzero_si128();
    let (mut at, mut hits) = (b.from, 0);
    loop {
        // Pick one position of each slot, and find out where it is in the table, and what gets there.
        for (new, index) in new.iter_mut().zip(&mut *index) {
            let load = |at: usize| load128(b.window[at as u16 as usize..].first_chunk::<16>().unwrap());
            let v = _mm256_set_m128i(load(at + 4 * step), load(at));
            let [x, y, z] = [x, y, z].map(|places| _mm256_shuffle_epi8(v, places));
            let bytes = _mm256_max_epu32(_mm256_max_epu32(x, y), z);
            // Minus 2 where the first position wins, minus 1 where the second one does
            let (x, y) = (_mm256_cmpeq_epi32(bytes, x), _mm256_cmpeq_epi32(bytes, y));
            let place = _mm256_add_epi32(third, _mm256_add_epi32(_mm256_or_si256(x, y), x));
            store256(new, _mm256_add_epi32(_mm256_slli_epi32::<{ POSITION_BITS as i32 }>(bytes), place));
            Index::highest(index, _mm256_and_si256(_mm256_mullo_epi32(bytes, all32(FACTOR)), all32(b.hash)));
            third = _mm256_add_epi32(third, all32(8 * step as u32));
            at += 8 * step;
        }

        for (new, index) in new.iter().zip(&*index) {
            no_unrolling();
            // Exchange the entries for those that are in the table, one after the other. What gets there minus what was there is then
            // the offset, or 0 or more than 32768.
            let mut four = |first: usize| {
                let mut one = |i: usize| core::mem::replace(index[first + i].of(table), new[first + i]) as i32;
                let old = _mm_cvtsi32_si128(one(0));
                let old = _mm_insert_epi32::<1>(old, one(1));
                let old = _mm_insert_epi32::<2>(old, one(2));
                let old = _mm_insert_epi32::<3>(old, one(3));
                _mm_sub_epi32(load128(&new.as_chunks::<4>().0[first / 4]), old)
            };
            let (low, high) = (four(0), four(4));

            // Make the list of hits. With 16 bits, 0 minus an offset has the highest bit only if it is one of 1 to 32768.
            let back = _mm_packus_epi32(low, high);
            let same = _mm_cmpeq_epi16(back, _mm_alignr_epi8::<14>(back, before));
            let good = _mm_andnot_si128(same, _mm_sub_epi16(_mm_setzero_si128(), back));
            let set = _mm_movemask_epi8(_mm_packs_epi16(good, good)) as u8;
            let order = load128(&orders[set as usize]);
            store128(part_mut::<_, 8, _>(start, hits, AHEAD), _mm_shuffle_epi8(here, order));
            store128(part_mut::<_, 8, _>(offset, hits, AHEAD), _mm_shuffle_epi8(_mm_sub_epi16(here, back), order));
            hits += set.count_ones() as usize;
            before = back;
            here = _mm_add_epi16(here, _mm_slli_epi16::<3>(steps));
        }
        if at >= to {
            return hits;
        }
    }
}

/// [`NEARER`] as a table for the upper 4 bits of an offset, plus what those below `NEAREST` have more. All others lose that again.
const NEAREST: u16 = 1 << 6;
const _: () = assert!(NEARER[(NEAREST - 1).leading_zeros() as usize] - NEARER[NEAREST.leading_zeros() as usize] == 2);
/// This gets to the upper 5 bits of `far`, where the bytes of a match are the exponent of a number plus so many, modulo 32.
const MORE: u8 = 8 << 3;
const _: () = assert!((127 + MORE as usize / 8) % 32 == BACK - 1);
const fn nearer() -> [u8; 16] {
    let (mut table, mut i) = ([0; 16], 0);
    while i < 16 {
        table[i] = NEARER[((i << 11 | NEAREST as usize) as u16).leading_zeros() as usize] + 2 + MORE;
        i += 1;
    }
    table
}

/// Does what `plain::compare` does. Then it puts at least one hit behind the list that is never worth it, and enough of them to
/// fill all lanes. Returns how many each lane has.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[cfg_attr(feature = "prof", inline(never))]
pub(super) fn compare(b: &Batch, n: usize, Lists { rows, .. }: &mut Lists, found: &mut Found) -> usize {
    let [start, both, offsets] = hits(found);
    // The first one has none before it.
    start[AHEAD - 1] = 0;
    // Which of the 32 bytes are the same, for 64 hits at a time, where `choose` has its rows later. With only 16, each vector below would
    // have to wait until all of its numbers are in the cache.
    let equal: &mut [[[u8; 4]; 16]; 4] = mem::seen_as(rows);
    let load = |at: &u16| load256(b.window[*at as usize..].first_chunk::<32>().unwrap());
    // The number of the highest bit, plus 127, because that is what the exponent of a floating-point number is, or 0
    let highest = |v| _mm256_srli_epi32::<23>(_mm256_castps_si256(_mm256_cvtepi32_ps(v)));
    let nearer = _mm256_broadcastsi128_si256(load128(mem::table(&const { nearer() })));
    // Some numbers come from this one by a single shift, which is less code than to make each of them.
    let ones = all16(!0);
    let front = _mm256_srli_epi32::<{ 32 - BACK as i32 }>(ones);
    let [least_exponent, farthest, near_enough] = [
        _mm256_srli_epi16::<9>(ones),
        _mm256_srli_epi16::<11>(ones),
        _mm256_srli_epi16::<{ 16 - NEAREST.ilog2() as i32 }>(ones),
    ];
    let mut i = 0;
    loop {
        // Those behind the last hit may be anything: every place is in the window, and what comes from them gets cleared below.
        let places = part::<_, 64, _>(start, i, AHEAD).iter().zip(part::<_, 64, _>(offsets, i, AHEAD));
        for (equal, (here, there)) in equal.as_flattened_mut().iter_mut().zip(places) {
            no_unrolling();
            *equal = _mm256_movemask_epi8(_mm256_cmpeq_epi8(load(here), load(there))).to_ne_bytes();
        }
        for equal in &*equal {
            let equal = equal.as_chunks::<8>().0;
            let equal = [load256(&equal[0]), load256(&equal[1])];
            // The highest bit below BACK that isn't set
            let before = equal.map(|e| highest(_mm256_andnot_si256(e, front)));
            let before = _mm256_subs_epu16(_mm256_packus_epi32(before[0], before[1]), least_exponent);
            // The lowest one from there on. What is missing here comes with `nearer`, see [`MORE`].
            let after = equal.map(|e| {
                let e = _mm256_srli_epi32::<{ BACK as i32 }>(e);
                highest(_mm256_andnot_si256(e, _mm256_sub_epi32(e, ones)))
            });
            let after = _mm256_packus_epi32(after[0], after[1]);
            // Packing puts what comes from hits 4 to 7 behind what comes from 8 to 11.
            let both_ends = _mm256_add_epi16(before, _mm256_slli_epi16::<11>(after));
            let both_ends = _mm256_permute4x64_epi64::<0b11_01_10_00>(both_ends);

            let here = load256(part::<_, 16, _>(start, i, AHEAD));
            let distance = _mm256_sub_epi16(here, load256(part::<_, 16, _>(start, i, AHEAD - 1)));
            let offset = _mm256_sub_epi16(here, load256(part::<_, 16, _>(offsets, i, AHEAD)));
            let near = _mm256_slli_epi16::<3>(_mm256_min_epu16(distance, farthest));
            let nearer = _mm256_shuffle_epi8(nearer, _mm256_srli_epi16::<11>(offset));
            let others = _mm256_slli_epi16::<1>(_mm256_cmpgt_epi16(offset, near_enough));
            let nearer = _mm256_slli_epi16::<8>(_mm256_add_epi16(nearer, others));

            store256(part_mut::<_, 16, _>(offsets, i, AHEAD), offset);
            store256(part_mut::<_, 16, _>(both, i, AHEAD), _mm256_add_epi16(_mm256_add_epi16(near, nearer), both_ends));
            i += 16;
        }
        if i >= n {
            break;
        }
    }

    let all = (n | (LANES * ROWS - 1)) + 1;
    let mut i = n;
    loop {
        no_unrolling();
        store256(part_mut::<_, 16, _>(both, i, AHEAD), _mm256_setzero_si256());
        i += 16;
        if i >= all {
            return all / LANES;
        }
    }
}

/// Does what `plain::choose` does.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[cfg_attr(feature = "prof", inline(never))]
pub(super) fn choose(cost: u8, rows: usize, lists: &mut Lists, found: &mut Found) {
    let (Lists { rows: next, choice, .. }, [_, both, _]) = (lists, hits(found));
    let zero = _mm256_setzero_si256();
    let (cost, longer, eights) = (all8(cost), all8(LONGER), all8(!7));
    let mut reach = [zero; 3];
    let mut more = [_mm256_set1_epi8(-1); 2];
    for i in 0..rows / ROWS {
        // The next rows of all lanes, from the list, which has all rows of the first lane, then those of the second, and so on
        for (lane, to) in next.iter_mut().enumerate().take(LANES / 2) {
            no_unrolling();
            let part = |lane: usize| load128(part::<_, 8, _>(both, ROWS * i + lane * rows, AHEAD));
            store256(to, _mm256_set_m128i(part(lane + LANES / 2), part(lane)));
        }
        // This takes four steps, and each one puts the first 8 of 16 vectors between the others. After that, the first vector
        // has the first byte of each one, and so on.
        for k in 0..4 * 8 {
            no_unrolling();
            let from = 2 * k - k % 8;
            let (v, w) = (load256(&next[from]), load256(&next[from + 8]));
            store256(&mut next[2 * k + 16], _mm256_unpacklo_epi8(v, w));
            store256(&mut next[2 * k + 17], _mm256_unpackhi_epi8(v, w));
        }
        let choice = part_mut::<_, ROWS, _>(choice, ROWS * i, 0);
        for ([near, far], choice) in next[4 * 16..].as_chunks::<2>().0.iter().zip(choice) {
            let (near, far) = (load256(near), load256(far));
            let distance = _mm256_and_si256(near, eights);
            let from = _mm256_slli_epi16::<3>(_mm256_andnot_si256(eights, near));
            let r = [
                _mm256_subs_epu8(reach[0], distance),
                _mm256_subs_epu8(reach[1], distance),
                _mm256_subs_epu8(reach[2], distance),
            ];
            let first = _mm256_max_epu8(r[0], from);
            let second = _mm256_adds_epu8(_mm256_max_epu8(r[1], from), more[0]);
            let third = _mm256_adds_epu8(_mm256_max_epu8(r[2], from), more[1]);
            let least = _mm256_min_epu8(first, _mm256_min_epu8(second, third));
            let worth = _mm256_add_epi8(_mm256_subs_epu8(far, cost), _mm256_subs_epu8(far, longer));
            let gain = _mm256_subs_epu8(worth, least);
            let not = _mm256_cmpeq_epi8(gain, zero);
            let (is_first, is_second) = (_mm256_cmpeq_epi8(least, first), _mm256_cmpeq_epi8(least, second));
            let way = _mm256_andnot_si256(is_first, _mm256_add_epi8(all8(2), is_second));
            store256(choice, _mm256_or_si256(way, not));

            // `not` is where nothing changes, and there, `gain` is 0.
            let change = |new, old| _mm256_blendv_epi8(new, old, not);
            reach = [change(_mm256_and_si256(far, eights), r[0]), change(r[0], r[1]), change(r[1], r[2])];
            more = [
                _mm256_or_si256(_mm256_and_si256(not, more[0]), gain),
                _mm256_adds_epu8(change(more[0], more[1]), gain),
            ];
        }
    }
}

/// Does what `plain::trace` does.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[cfg_attr(feature = "prof", inline(never))]
pub(super) fn trace(mut row: usize, lists: &mut Lists) {
    let zero = _mm256_setzero_si256();
    let (mut way, mut bits) = (zero, zero);
    while row != 0 {
        row -= 1;
        let choice = load256(&lists.choice[row % (HITS / LANES)]);
        let worth_it = _mm256_cmpgt_epi8(choice, _mm256_set1_epi8(-1));
        let take = _mm256_and_si256(worth_it, _mm256_cmpeq_epi8(way, zero));
        way = _mm256_blendv_epi8(_mm256_add_epi8(way, worth_it), choice, take);
        bits = _mm256_sub_epi8(_mm256_add_epi8(bits, bits), take);
        // This is only complete after every eighth row, but a branch would cost more.
        store256(&mut lists.chosen[row % (HITS / LANES) / 8], bits);
    }
}

/// Does what `plain::collect` does.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[cfg_attr(feature = "prof", inline(never))]
pub(super) fn collect(b: &Batch, rows: usize, count: usize, lists: &mut Lists, found: &mut Found) -> bool {
    let (Lists { chosen, choice, .. }, [starts, ends, offsets]) = (lists, hits(found));
    // The numbers of the chosen matches that may go on behind the bytes that were compared. Nobody needs the choices any more.
    let open: &mut [[u8; 2]; 16 * (HITS / LANES + ROWS)] = mem::seen_as(choice);
    let orders = &b.constants.orders;
    // Three vectors would take 16 bytes each.
    let few = mem::table(&[7u16, 31, MIN_MATCH as u16]);
    let [seven, longest, shortest] = [&few[0], &few[1], &few[2]].map(|&x| _mm_set1_epi16(x as i16));
    // Moves those that were chosen to the start of the lists.
    let (mut n, mut i, mut from) = (0, 0, 0);
    while i < count {
        let set = chosen.as_flattened()[from % (HITS / 8)];
        // The next rows of the same lane, or the first ones of the next lane
        from += LANES;
        if from >= rows / 8 * LANES {
            from -= rows / 8 * LANES - 1;
        }
        let moves = load128(&orders[set as usize]);
        for list in [&mut *starts, &mut *ends, &mut *offsets] {
            let some = _mm_shuffle_epi8(load128(part::<_, 8, _>(list, i, AHEAD)), moves);
            store128(part_mut::<_, 8, _>(list, n, AHEAD), some);
        }
        n += set.count_ones() as usize;
        i += 8;
    }
    // What comes next has room for half of the hits. Each match has bytes that those before it don't have, so there are fewer. If not, the
    // rest would only be missing.
    let n = n.min(HITS / 2 - 8);
    // What fills the last vector ends where it starts, so it gets left out.
    *part_mut::<_, 8, _>(ends, n, AHEAD) = [0; 8];

    // Their first byte and their end so far, and a list of those that may go on. All of that goes behind them. So the results, which have
    // twice as many bits, take their place, and never overwrite what is still needed.
    let lists = hits(found);
    let behind = n / 8 * 8 + 8;
    let limit = _mm_set1_epi16(b.limit as i16);
    let (mut open_count, mut more, mut i) = (0, 0, behind);
    loop {
        let [start, both, offset] = lists.each_ref().map(|list| load128(part::<_, 8, _>(list, i - behind, AHEAD)));
        let at = _mm_add_epi16(start, _mm_set1_epi16(1));
        let length = _mm_srli_epi16::<11>(both);
        let end = _mm_add_epi16(at, length);
        let new = [_mm_add_epi16(at, _mm_and_si128(both, seven)), end, offset];
        for (list, v) in lists.iter_mut().zip(new) {
            store128(part_mut::<_, 8, _>(list, i, AHEAD), v);
        }
        let all = _mm_cmpeq_epi16(length, longest);
        // Some end behind the segment. The others get counted here, because the next loop has no register left for that. With their number in
        // memory, it takes a quarter more time on Zen 5.
        let outside = _mm_cmpeq_epi16(_mm_max_epu16(end, limit), end);
        let sets = _mm_movemask_epi8(_mm_packs_epi16(all, _mm_andnot_si128(outside, all))) as u32;
        more += (sets >> 8).count_ones() as usize;
        let all = sets as u8;
        // Each entry has a number in the upper 7 bits, too.
        let numbers = _mm_srli_epi16::<9>(load128(&orders[all as usize]));
        store128(part_mut::<_, 8, _>(open, open_count, 0), _mm_add_epi16(numbers, _mm_set1_epi16(i as i16)));
        open_count += all.count_ones() as usize;
        i += 8;
        if i >= behind + n {
            break;
        }
    }

    // Follow them to where they really end.
    let load = |at: usize| load256(b.window[at as u16 as usize..].first_chunk::<32>().unwrap());
    let ([_, ends, offsets], mut done) = (lists, 0);
    for i in 0..open_count {
        let i = AHEAD + u16::from_ne_bytes(open[i % (HITS / 2)]) as usize % HITS;
        let mut at = ends[i] as usize;
        loop {
            let there = load(at.wrapping_sub(offsets[i] as usize));
            let same = _mm256_movemask_epi8(_mm256_cmpeq_epi8(load(at), there)) as u32;
            at += same.trailing_ones() as usize;
            if same != !0 || at >= b.limit {
                break;
            }
            // Only here, so that most matches don't have to wait for the one before them
            at = at.max(done);
        }
        done = done.max(at);
        ends[i] = at as u16;
    }

    // Each one starts where all before it have ended, if that is later, and is left out if fewer than 3 bytes remain.
    let all16 = |v: usize| _mm_set1_epi16(v as i16);
    let (mut done, floor) = (all16(b.from), all16(b.floor));
    let (mut to, mut i) = (0, behind);
    loop {
        let [start, end, offset] = hits(found).each_ref().map(|list| load128(part::<_, 8, _>(list, i, AHEAD)));
        let end = _mm_min_epu16(end, all16(b.limit));
        // The largest end of all up to each one
        let most = _mm_max_epu16(end, _mm_bslli_si128::<2>(end));
        let most = _mm_max_epu16(most, _mm_bslli_si128::<4>(most));
        let most = _mm_max_epu16(_mm_max_epu16(most, _mm_bslli_si128::<8>(most)), done);
        let start = _mm_max_epu16(start, _mm_alignr_epi8::<14>(most, done));
        let start = _mm_max_epu16(start, _mm_add_epi16(offset, floor));
        done = _mm_shuffle_epi8(most, all16(0x0f0e));
        let good = _mm_cmpeq_epi16(_mm_max_epu16(end, _mm_adds_epu16(start, shortest)), end);
        let set = _mm_movemask_epi8(_mm_packs_epi16(good, good)) as u8;
        let order = load128(&orders[set as usize]);
        let new = [_mm_sub_epi16(start, floor), _mm_sub_epi16(end, floor), offset];
        for (list, v) in found.parts::<ROOM>().into_iter().zip(new) {
            store256(part_mut::<_, 8, _>(list, to, 1), _mm256_cvtepu16_epi32(_mm_shuffle_epi8(v, order)));
        }
        to += set.count_ones() as usize;
        i += 8;
        if i >= behind + n {
            break;
        }
    }
    found.count = to;
    are_long(to, more)
}

#[cfg(test)]
simd_fn! { Avx2 = "avx2,bmi1,bmi2,lzcnt,popcnt";
    /// Does each pass of a batch twice, and compares the results.
    pub(super) fn compare_with_plain(b: &Batch, base: u32, fast: (&mut Table, &mut Lists, &mut Found), slow: (&mut Table, &mut Lists, &mut Found), what: &str) -> usize {
        let (table, lists, found) = fast;
        let (plain_table, plain, other) = slow;
        let to = b.limit.min(b.from + BATCH);
        let step = step_for(b, lists.long);
        let n = find(step, b, base, to, table, lists, found);
        assert_eq!(n, plain::find(step, b, base, to, plain_table, other), "{what}");
        assert!(*table == *plain_table, "{what}");
        assert_eq!(hits(found)[0][AHEAD..][..n], hits(other)[0][AHEAD..][..n], "{what}");
        assert_eq!(hits(found)[2][AHEAD..][..n], hits(other)[2][AHEAD..][..n], "{what}");
        let rows = compare(b, n, lists, found);
        plain::compare(b, n, other);
        for i in AHEAD..AHEAD + n {
            let hit = |f: &mut Found| hits(f).map(|list| list[i]);
            assert_eq!(hit(found), hit(other), "{what}, hit {i} of {n}");
        }
        hits(other)[1][AHEAD..][..rows * LANES].copy_from_slice(&hits(found)[1][AHEAD..][..rows * LANES]);
        choose(b.cost as u8, rows, lists, found);
        plain::choose(b.cost as u8, rows, plain, other);
        assert!(lists.choice[..rows] == plain.choice[..rows], "{what}");
        trace(rows, lists);
        plain::trace(rows, plain);
        assert!(lists.chosen[..rows / 8] == plain.chosen[..rows / 8], "{what}");
        lists.long = collect(b, rows, n, lists, found);
        other.count = 0;
        assert_eq!(lists.long, plain::collect(b, rows, plain, other), "{what}");
        let matches = |f: &super::super::block::Matches| (1..=f.count).map(|i| f.get(i)).collect::<alloc::vec::Vec<_>>();
        assert_eq!(matches(found), matches(other), "{what}");
        to
    }
}
