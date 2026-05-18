//! Myers diff algorithm — computes edit script between two line sequences.

use crate::diff::{DiffLine, Hunk};

/// Compute hunks between old and new text with given context lines.
pub fn compute_hunks(old: &str, new: &str, context: usize) -> Vec<Hunk> {
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();
    let edits = myers_diff(&old_lines, &new_lines);
    group_into_hunks(&edits, &old_lines, &new_lines, context)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edit {
    Equal(usize, usize),
    Insert(usize),
    Delete(usize),
}

fn myers_diff<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<Edit> {
    let n = old.len();
    let m = new.len();
    if n == 0 && m == 0 {
        return Vec::new();
    }
    if n == 0 {
        return (0..m).map(Edit::Insert).collect();
    }
    if m == 0 {
        return (0..n).map(Edit::Delete).collect();
    }
    let max = n + m;
    let size = 2 * max + 1;
    let mut v = vec![0usize; size];
    let mut trace: Vec<Vec<usize>> = Vec::new();
    let idx = |k: isize| -> usize { (k + max as isize).unsigned_abs() };

    'outer: for d in 0..=max {
        trace.push(v.clone());
        for k in (-(d as isize)..=(d as isize)).step_by(2) {
            let mut x = if k == -(d as isize) || (k != d as isize && v[idx(k - 1)] < v[idx(k + 1)]) {
                v[idx(k + 1)]
            } else {
                v[idx(k - 1)] + 1
            };
            let mut y = (x as isize - k).unsigned_abs();
            while x < n && y < m && old[x] == new[y] {
                x += 1;
                y += 1;
            }
            v[idx(k)] = x;
            if x >= n && y >= m {
                break 'outer;
            }
        }
    }

    backtrack(&trace, n, m, max)
}

fn backtrack(trace: &[Vec<usize>], n: usize, m: usize, max: usize) -> Vec<Edit> {
    let idx = |k: isize| -> usize { (k + max as isize).unsigned_abs() };
    let mut edits = Vec::new();
    let mut x = n;
    let mut y = m;

    for d in (0..trace.len()).rev() {
        let v = &trace[d];
        let k = x as isize - y as isize;
        let prev_k = if k == -(d as isize) || (k != d as isize && v[idx(k - 1)] < v[idx(k + 1)]) {
            k + 1
        } else {
            k - 1
        };
        let prev_x = v[idx(prev_k)];
        let prev_y = (prev_x as isize - prev_k).unsigned_abs();
        while x > prev_x && y > prev_y {
            x -= 1;
            y -= 1;
            edits.push(Edit::Equal(x, y));
        }
        if d > 0 {
            if x == prev_x {
                y -= 1;
                edits.push(Edit::Insert(y));
            } else {
                x -= 1;
                edits.push(Edit::Delete(x));
            }
        }
    }
    edits.reverse();
    edits
}

fn group_into_hunks(edits: &[Edit], old: &[&str], new: &[&str], context: usize) -> Vec<Hunk> {
    let mut hunks: Vec<Hunk> = Vec::new();
    let mut i = 0;
    while i < edits.len() {
        if matches!(edits[i], Edit::Equal(_, _)) {
            i += 1;
            continue;
        }
        let (ctx_start, ctx_end) = find_hunk_boundaries(edits, i, context);
        hunks.push(build_hunk(edits, old, new, ctx_start, ctx_end));
        i = ctx_end;
    }
    hunks
}

fn find_hunk_boundaries(edits: &[Edit], start: usize, context: usize) -> (usize, usize) {
    let ctx_start = start.saturating_sub(context);
    let mut i = start;
    while i < edits.len() {
        match edits[i] {
            Edit::Equal(_, _) => {
                let run = edits[i..].iter().take_while(|e| matches!(e, Edit::Equal(_, _))).count();
                if run > context * 2 {
                    return (ctx_start, i + context);
                }
                i += run;
            }
            _ => {
                i += 1;
            }
        }
    }
    (ctx_start, i.min(edits.len()))
}

fn build_hunk(edits: &[Edit], old: &[&str], new: &[&str], ctx_start: usize, ctx_end: usize) -> Hunk {
    let (old_start, new_start) = match edits[ctx_start] {
        Edit::Equal(ox, nx) => (ox, nx),
        Edit::Delete(ox) => (ox, find_new_pos(edits, ctx_start)),
        Edit::Insert(nx) => (find_old_pos(edits, ctx_start), nx),
    };
    let mut hunk = Hunk::new(old_start, 0, new_start, 0);
    let mut oc = 0usize;
    let mut nc = 0usize;
    for edit in &edits[ctx_start..ctx_end] {
        match *edit {
            Edit::Equal(ox, _) => {
                hunk.push_line(DiffLine::Context(old[ox].to_string()));
                oc += 1;
                nc += 1;
            }
            Edit::Delete(ox) => {
                hunk.push_line(DiffLine::Removed(old[ox].to_string()));
                oc += 1;
            }
            Edit::Insert(nx) => {
                hunk.push_line(DiffLine::Added(new[nx].to_string()));
                nc += 1;
            }
        }
    }
    hunk.old_count = oc;
    hunk.new_count = nc;
    hunk
}

fn find_new_pos(edits: &[Edit], from: usize) -> usize {
    for e in &edits[..from] {
        if let Edit::Equal(_, ny) | Edit::Insert(ny) = *e {
            return ny;
        }
    }
    0
}

fn find_old_pos(edits: &[Edit], from: usize) -> usize {
    for e in &edits[..from] {
        if let Edit::Equal(ox, _) | Edit::Delete(ox) = *e {
            return ox;
        }
    }
    0
}
