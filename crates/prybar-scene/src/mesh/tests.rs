use super::fixtures::{ir, tri_model};
use super::*;
use prybar_mdl::ir::SubModel;

#[test]
fn out_of_range_triangles_are_dropped_not_fatal() {
    let scene = build(
        &ir(vec![tri_model(vec![[0, 1, 2], [0, 1, 9]], 0)]),
        &Pick::default(),
    )
    .unwrap();
    assert_eq!(scene.indices, vec![0, 1, 2]);
    assert_eq!(scene.bounds.max, [2.0, 0.0, 4.0]);
}

#[test]
fn skin_and_body_choice_apply() {
    let models = vec![tri_model(vec![[0, 1, 2]], 0), tri_model(vec![[2, 1, 0]], 1)];
    let scene = build(
        &ir(models.clone()),
        &Pick {
            body: vec![1],
            skin: 1,
            lod: 0,
        },
    )
    .unwrap();
    assert_eq!(scene.indices, vec![2, 1, 0]);
    assert_eq!(scene.parts[0].material, 0);
    // An out-of-range body choice falls back to the first model.
    let scene = build(
        &ir(models),
        &Pick {
            body: vec![7],
            ..Pick::default()
        },
    )
    .unwrap();
    assert_eq!(scene.indices, vec![0, 1, 2]);
}

#[test]
fn empty_model_is_an_error() {
    assert!(build(&ModelIr::default(), &Pick::default()).is_err());
    assert!(build(&ir(vec![SubModel::default()]), &Pick::default()).is_err());
}

#[test]
fn single_keeps_one_choice_and_tolerates_bad_indices() {
    let models = vec![tri_model(vec![[0, 1, 2]], 0), tri_model(vec![[2, 1, 0]], 1)];
    let scene = single(&ir(models.clone()), (0, 1), &Pick::default());
    assert_eq!(scene.indices, vec![2, 1, 0]);
    assert_eq!(scene.spans.len(), 1);
    let only = single_indices(&ir(models.clone()), (0, 1), &Pick::default());
    assert_eq!((only.indices, only.parts), (scene.indices, scene.parts));
    assert!(only.vertices.is_empty());
    assert!(single(&ir(models), (3, 0), &Pick::default())
        .vertices
        .is_empty());
}
