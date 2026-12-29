use std::collections::{HashMap,BTreeMap,HashSet,VecDeque};
fn main(){
    let mut q: VecDeque<i64> = VecDeque::new(); q.push_back(1); q.push_back(2); q.push_front(0);
    while let Some(v)=q.pop_front(){ println!("{}",v); }
    let mut m = BTreeMap::new(); m.insert("b",2); m.insert("a",1);
    for (k,v) in &m { println!("{} {}",k,v); }
    let mut h: HashMap<String,i64> = HashMap::new();
    for w in "a b a c a".split_whitespace() { *h.entry(w.to_string()).or_insert(0)+=1; }
    let mut ks: Vec<_> = h.iter().collect(); ks.sort_by(|a,b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (k,v) in ks { println!("{}={}",k,v); }
}
