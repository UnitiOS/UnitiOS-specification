//! Values held in memory, in two layouts, both cut into parts:
//!
//! - `Dense`: one array per field, a value found by its position. The leanest.
//! - `Keyed`: a hash map from (entity, field) to the value. The general one:
//!   a value is found by its name alone, as a store of facts would.
//!
//! One part is touched by one thread at a time, so no lock is needed; a part
//! stands for one organisation, or a slice of one.

use crate::expr::{boolean, num, Ctx, Model, Node};
use crate::num::Num;
use rustc_hash::FxBuildHasher;
use std::collections::HashMap;

/// The rules and slots of the order model, looked up once.
pub struct Linked<'a> {
    pub amount: &'a Node,
    pub cond: &'a Node,
    pub sum_of: u32,
    pub qty: u32,
    pub price: u32,
    pub amount_out: u32,
    pub discount: u32,
    pub limit: u32,
    pub n_lines: u32,
    pub total_out: u32,
    pub flag_out: u32,
    pub n_order_fields: usize,
    pub n_line_fields: usize,
}

impl<'a> Linked<'a> {
    pub fn new(m: &'a Model) -> Linked<'a> {
        Linked {
            amount: m.formula("amount"),
            cond: m.formula("over_limit"),
            sum_of: m.sum_of("total"),
            qty: m.slot("line", "qty"),
            price: m.slot("line", "price"),
            amount_out: m.rules["amount"].out,
            discount: m.slot("order", "discount"),
            limit: m.slot("order", "limit"),
            n_lines: m.slot("order", "n_lines"),
            total_out: m.rules["total"].out,
            flag_out: m.rules["over_limit"].out,
            n_order_fields: m.slots["order"].len(),
            n_line_fields: m.slots["line"].len(),
        }
    }
}

pub trait Part: Send + Sync + Sized {
    fn new(k: &Linked) -> Self;
    fn n_orders(&self) -> usize;
    fn n_values(&self) -> usize;
    fn n_big(&self) -> usize;
    fn push_order(&mut self, order_no: u64, discount: Num, limit: Num, lines: &mut Vec<(Num, Num)>, k: &Linked);
    fn set_discount(&mut self, oi: usize, d: Num, k: &Linked);
    /// All values of one order again: each line's amount, the total, the flag.
    fn compute_order(&mut self, oi: usize, k: &Linked) -> usize;
    /// Only the simple rule: the formula of every line of one order.
    fn compute_lines(&mut self, oi: usize, k: &Linked) -> usize;
    fn dump(&self, oi: usize, k: &Linked, out: &mut String);
}

fn dump_line(out: &mut String, tag: &str, v: &Num) {
    use std::fmt::Write;
    let _ = writeln!(out, "{tag}\t{v}");
}

// ---------- dense ----------

pub struct Dense {
    o: Vec<Vec<Num>>,
    l: Vec<Vec<Num>>,
    start: Vec<u32>,
}

struct DLine<'a> {
    p: &'a Dense,
    li: usize,
    oi: usize,
}

impl Ctx for DLine<'_> {
    #[inline]
    fn field(&self, s: u32) -> &Num {
        &self.p.l[s as usize][self.li]
    }
    #[inline]
    fn parent(&self, s: u32) -> &Num {
        &self.p.o[s as usize][self.oi]
    }
}

struct DOrder<'a> {
    p: &'a Dense,
    oi: usize,
}

impl Ctx for DOrder<'_> {
    #[inline]
    fn field(&self, s: u32) -> &Num {
        &self.p.o[s as usize][self.oi]
    }
    fn parent(&self, _: u32) -> &Num {
        unreachable!("an order has no parent")
    }
}

impl Part for Dense {
    fn new(k: &Linked) -> Dense {
        Dense {
            o: (0..k.n_order_fields).map(|_| Vec::new()).collect(),
            l: (0..k.n_line_fields).map(|_| Vec::new()).collect(),
            start: vec![0],
        }
    }
    fn n_orders(&self) -> usize {
        self.start.len() - 1
    }
    fn n_values(&self) -> usize {
        self.o.iter().chain(self.l.iter()).map(Vec::len).sum()
    }
    fn n_big(&self) -> usize {
        self.o.iter().chain(self.l.iter()).flatten().filter(|v| !v.is_small()).count()
    }
    fn push_order(&mut self, _order_no: u64, discount: Num, limit: Num, lines: &mut Vec<(Num, Num)>, k: &Linked) {
        for (slot, col) in self.o.iter_mut().enumerate() {
            let slot = slot as u32;
            col.push(if slot == k.discount {
                discount.clone()
            } else if slot == k.limit {
                limit.clone()
            } else if slot == k.n_lines {
                Num::int(lines.len() as i64)
            } else {
                Num::zero()
            });
        }
        for (q, p) in lines.drain(..) {
            for (slot, col) in self.l.iter_mut().enumerate() {
                let slot = slot as u32;
                col.push(if slot == k.qty {
                    q.clone()
                } else if slot == k.price {
                    p.clone()
                } else {
                    Num::zero()
                });
            }
        }
        self.start.push(self.l[0].len() as u32);
    }
    fn set_discount(&mut self, oi: usize, d: Num, k: &Linked) {
        self.o[k.discount as usize][oi] = d;
    }
    fn compute_lines(&mut self, oi: usize, k: &Linked) -> usize {
        let (s, e) = (self.start[oi] as usize, self.start[oi + 1] as usize);
        for li in s..e {
            let v = num::<Num, _>(k.amount, &DLine { p: self, li, oi }, None).expect("amount");
            self.l[k.amount_out as usize][li] = v;
        }
        e - s
    }
    fn compute_order(&mut self, oi: usize, k: &Linked) -> usize {
        let n = self.compute_lines(oi, k);
        let (s, e) = (self.start[oi] as usize, self.start[oi + 1] as usize);
        let mut t = Num::zero();
        for v in &self.l[k.sum_of as usize][s..e] {
            t = t.add(v);
        }
        self.o[k.total_out as usize][oi] = t;
        let f = boolean::<Num, _>(k.cond, &DOrder { p: self, oi }, None).expect("condition");
        self.o[k.flag_out as usize][oi] = Num::int(f as i64);
        n + 2
    }
    fn dump(&self, oi: usize, k: &Linked, out: &mut String) {
        for li in self.start[oi] as usize..self.start[oi + 1] as usize {
            dump_line(out, "A", &self.l[k.amount_out as usize][li]);
        }
        dump_line(out, "T", &self.o[k.total_out as usize][oi]);
        out.push_str(if self.o[k.flag_out as usize][oi].is_zero() { "F\tfalse\n" } else { "F\ttrue\n" });
    }
}

// ---------- keyed ----------

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    ent: u64,
    field: u32,
}

pub struct Keyed {
    map: HashMap<Key, Num, FxBuildHasher>,
    ids: Vec<u64>,
}

impl Keyed {
    #[inline]
    fn get(&self, ent: u64, field: u32) -> &Num {
        self.map.get(&Key { ent, field }).expect("a value is missing")
    }
    /// The size of one slot of the map, and its number of slots.
    pub fn slot_bytes_and_capacity(&self) -> (usize, usize) {
        (std::mem::size_of::<(Key, Num)>() + 1, self.map.capacity())
    }
}

/// A line's entity number: its order's number, then its place among the lines.
const LINE_BITS: u32 = 6;

struct KEnt<'a> {
    p: &'a Keyed,
    ent: u64,
    parent: u64,
}

impl Ctx for KEnt<'_> {
    #[inline]
    fn field(&self, s: u32) -> &Num {
        self.p.get(self.ent, s)
    }
    #[inline]
    fn parent(&self, s: u32) -> &Num {
        self.p.get(self.parent, s)
    }
}

impl Part for Keyed {
    fn new(_: &Linked) -> Keyed {
        Keyed { map: HashMap::with_hasher(FxBuildHasher), ids: Vec::new() }
    }
    fn n_orders(&self) -> usize {
        self.ids.len()
    }
    fn n_values(&self) -> usize {
        self.map.len()
    }
    fn n_big(&self) -> usize {
        self.map.values().filter(|v| !v.is_small()).count()
    }
    fn push_order(&mut self, order_no: u64, discount: Num, limit: Num, lines: &mut Vec<(Num, Num)>, k: &Linked) {
        assert!(lines.len() < (1 << LINE_BITS));
        let ent = order_no << LINE_BITS;
        self.ids.push(order_no);
        self.map.insert(Key { ent, field: k.discount }, discount);
        self.map.insert(Key { ent, field: k.limit }, limit);
        self.map.insert(Key { ent, field: k.n_lines }, Num::int(lines.len() as i64));
        self.map.insert(Key { ent, field: k.total_out }, Num::zero());
        self.map.insert(Key { ent, field: k.flag_out }, Num::zero());
        for (i, (q, p)) in lines.drain(..).enumerate() {
            let le = ent | (i as u64 + 1);
            self.map.insert(Key { ent: le, field: k.qty }, q);
            self.map.insert(Key { ent: le, field: k.price }, p);
            self.map.insert(Key { ent: le, field: k.amount_out }, Num::zero());
        }
    }
    fn set_discount(&mut self, oi: usize, d: Num, k: &Linked) {
        self.map.insert(Key { ent: self.ids[oi] << LINE_BITS, field: k.discount }, d);
    }
    fn compute_lines(&mut self, oi: usize, k: &Linked) -> usize {
        let ent = self.ids[oi] << LINE_BITS;
        let n = self.get(ent, k.n_lines).as_i64().expect("n_lines") as u64;
        for i in 1..=n {
            let v = num::<Num, _>(k.amount, &KEnt { p: self, ent: ent | i, parent: ent }, None).expect("amount");
            self.map.insert(Key { ent: ent | i, field: k.amount_out }, v);
        }
        n as usize
    }
    fn compute_order(&mut self, oi: usize, k: &Linked) -> usize {
        let n = self.compute_lines(oi, k) as u64;
        let ent = self.ids[oi] << LINE_BITS;
        let mut t = Num::zero();
        for i in 1..=n {
            t = t.add(self.get(ent | i, k.sum_of));
        }
        self.map.insert(Key { ent, field: k.total_out }, t);
        let f = boolean::<Num, _>(k.cond, &KEnt { p: self, ent, parent: ent }, None).expect("condition");
        self.map.insert(Key { ent, field: k.flag_out }, Num::int(f as i64));
        n as usize + 2
    }
    fn dump(&self, oi: usize, k: &Linked, out: &mut String) {
        let ent = self.ids[oi] << LINE_BITS;
        let n = self.get(ent, k.n_lines).as_i64().expect("n_lines") as u64;
        for i in 1..=n {
            dump_line(out, "A", self.get(ent | i, k.amount_out));
        }
        dump_line(out, "T", self.get(ent, k.total_out));
        out.push_str(if self.get(ent, k.flag_out).is_zero() { "F\tfalse\n" } else { "F\ttrue\n" });
    }
}
