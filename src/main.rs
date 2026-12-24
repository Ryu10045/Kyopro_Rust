//Library repositry: https://github.com/Ryu10045/Kyopro_Rust
//                   https://app.notion.com/p/107c05776a0e80e1b2c4e03513ce5772?source=copy_link

#![allow(unused_imports)]
use std::{println, todo, vec};

use proconio::{marker::Chars, input};
use std::collections::HashMap;

fn main() {
    input! {
        n: usize,    
        st: [(Chars, Chars); n],
    }

    let mut id = HashMap::new();

    for (s, t) in &st{
        let idx = id.len();
        id.entry(s.clone()).or_insert(idx);

        let idx = id.len();
        id.entry(t.clone()).or_insert(idx);
    }

    let mut g: Vec<Vec<usize>> = vec![Vec::new();id.len()];

    for (s, t) in &st {
        g[id[s]].push(id[t]);
    }

    let opsorted = topological_sort(&g);

    if opsorted.is_some() {
        println!("Yes");
    }else{
        println!("No");
    }
}

use std::collections::VecDeque;
fn topological_sort(g: &Vec<Vec<usize>>) -> Option<Vec<usize>> {
    let mut result = Vec::new();
    let mut indegrees = vec![0; g.len()];

    for vv in g {
        for &next in vv{
            indegrees[next] += 1;
        }
    }

    let mut queue: VecDeque<usize> = (0..g.len()).filter(|&i| indegrees[i] == 0).collect();

    while !queue.is_empty() {
        let next = queue.pop_front().unwrap();
        result.push(next);

        for &v in &g[next] {
            indegrees[v] -= 1;
            if indegrees[v] == 0 {
                queue.push_back(v);
            }
        }
    }
		
	if result.len() == g.len() {
        Some(result)
    }else {
        None
    }
}

