use super::*;
use btrfs_structs::{Key, ItemType};

#[test]
fn test_key_new() {
	assert_eq!(
		Key::new(1, ItemType::Root, 2),
		Key { key_id: 1, key_type: ItemType::Root, key_offset: 2 }
	);
}
