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
	
    // 閉路を含んでいれば None を返す
	if result.len() == g.len() {
        Some(result)
    }else {
        None
    }
}

/// トポロジカルソートされたもののうち、辞書式順序で最小のものを返す
use std::collections::BinaryHeap;
use std::cmp::Reverse;
fn topological_sort_with_minheap(g: &Vec<Vec<usize>>) -> Option<Vec<usize>> {
    let mut result = Vec::new();
    let mut indegrees = vec![0; g.len()];

    for vv in g {
        for &next in vv{
            indegrees[next] += 1;
        }
    }

    let mut queue= BinaryHeap::new();

    for (i,&deg) in indegrees.iter().enumerate() {
        if deg == 0 {
            queue.push(Reverse(i));
        }
    }

    while !queue.is_empty() {
        let next = queue.pop().unwrap();
        result.push(next.0);

        for &v in &g[next.0] {
            indegrees[v] -= 1;
            if indegrees[v] == 0 {
                queue.push(Reverse(v));
            }
        }
    }

    // 閉路を含んでいれば None を返す
    if result.len() == g.len() {
        Some(result)
    }else {
        None
    }
}