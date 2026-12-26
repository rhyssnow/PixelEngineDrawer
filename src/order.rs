use crate::perspective::{camera, renderObject};
use std::collections::VecDeque;

pub fn sort (renderObjects: &mut Vec<renderObject>, activeObject: &mut Option<usize>) {
    let relationships = findRelationships(renderObjects);
    mainSort(renderObjects, relationships, activeObject);
}

fn findRelationships (renderObjects: &Vec<renderObject>) -> Vec<(usize, usize)> {
    let mut results = Vec::new();

    for (pos1, renderObject1) in renderObjects.iter().enumerate() {
        let distance1 = renderObject1.ballastPointCW.z;

        for (pos2, renderObject2) in renderObjects.iter().enumerate().skip(pos1 + 1) {
            let distance2 = renderObject2.ballastPointCW.z;
            if distance1 > distance2 {
                results.push((pos1, pos2));
            }
            else {
                results.push((pos2, pos1));
            }
        }
    }
    results
}
fn mainSort (renderObjects: &mut Vec<renderObject>, relationships: Vec<(usize, usize)>, activeObject: &mut Option<usize>) {
    let len = renderObjects.len();

    let mut indegree = vec![0; len];
    let mut queue = VecDeque::new();
    let mut graph = vec![Vec::new(); len];
    let mut order = Vec::new();

    for (from, to) in relationships {
        graph[from].push(to);
        indegree[to] += 1;
    }

    for i in 0..len {
        if indegree[i] == 0 {
            queue.push_back(i);
        }
    }

    while let Some(top) = queue.pop_front() {
        order.push(top);

        for &next in &graph[top] {
            indegree[next] -= 1;

            if indegree[next] == 0 {
                queue.push_back(next);
            }
        }
    }

    let mut result = Vec::new();

    if order.len() != len {
        return;
    }

    let mut updated = false;

    for pos in order {
        if activeObject.is_some() {
            if activeObject.unwrap() == pos && !updated {
                *activeObject = Some(result.len());
                updated = true;
            }
        }
        result.push(renderObjects[pos].clone());
    }

    *renderObjects = result;
}