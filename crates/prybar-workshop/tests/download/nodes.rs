use prybar_workshop::WorkshopNode;

pub fn item(id: u64, title: &str) -> WorkshopNode {
    WorkshopNode {
        item_id: id,
        title: title.into(),
        size: 100,
        ..Default::default()
    }
}

pub fn collection(id: u64, children: &[u64]) -> WorkshopNode {
    WorkshopNode {
        item_id: id,
        title: format!("pack {id}"),
        collection: true,
        children: children.to_vec(),
        ..Default::default()
    }
}
