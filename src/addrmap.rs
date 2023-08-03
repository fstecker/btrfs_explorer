use crate::btrfs_structs::{ParseBin, Key, ChunkItem, Leaf, Value, Superblock, LogToPhys, ParseError};

#[derive(Debug)]
pub struct AddressMap(Vec<(u64,u64,Vec<(u64,u64)>)>);

// TODO: support for internal nodes, multiple devices?
impl AddressMap {
	pub fn new(image: &[u8]) -> Result<AddressMap, ParseError> {
		let superblock = Superblock::parse(&image[0x10000..])?;
		let bootstrap_addr = AddressMap::from_superblock(&superblock)?;

		let chunk_root_log = superblock.chunk_root;
		println!("Chunk Tree Root Logical Address: {:016x}", chunk_root_log);

		let chunk_root_phys = bootstrap_addr.to_phys(chunk_root_log).unwrap();
		println!("Chunk Tree Root Physical Address: {:016x}", chunk_root_phys);

		let chunk_root = Leaf::parse(&image[chunk_root_phys as usize..])?;

		let mut addr_map = Vec::new();
		for item in chunk_root.items {
			let chunk_key = item.key;
			if let Value::Chunk(chunk_value) = item.value {
				addr_map.push((
					chunk_key.key_offset,
					chunk_value.size,
					chunk_value.stripes.iter()
						.map(|stripe|(stripe.devid, stripe.offset))
						.collect()
				));
			}
		}

		addr_map.sort_by_key(|x|x.0);
		println!("Address Table: {:?}", addr_map);
		Ok(AddressMap(addr_map))
	}

	pub fn from_superblock(superblock: &Superblock) -> Result<AddressMap, ParseError> {
		let sys_chunk_array_size = superblock.sys_chunk_array_size;
		let sys_chunk_array: &[u8] = &superblock.sys_chunk_array;
		let mut addr_map = Vec::new();
		let mut len: usize = 0;

		while len < sys_chunk_array_size as usize {
			let chunk_key: Key = Key::parse(&sys_chunk_array[len .. ])?;
			let chunk_value: ChunkItem = ChunkItem::parse(&sys_chunk_array[len+0x11 .. ])?;

			addr_map.push((
				chunk_key.key_offset,
				chunk_value.size,
				chunk_value.stripes.iter()
					.map(|stripe|(stripe.devid, stripe.offset))
					.collect()
			));
			len += 0x41 + 0x20 * chunk_value.stripes.len();
		}

		addr_map.sort_by_key(|x|x.0);
		println!("Bootstrap Address Table: {:?}", addr_map);
		Ok(AddressMap(addr_map))
	}
}

impl LogToPhys for AddressMap {
	fn to_phys(&self, log: u64) -> Option<u64> {
		let index = match self.0.binary_search_by_key(&log, |x|x.0) {
			Ok(idx) => idx as usize,
			Err(idx) => if idx == 0 {
				return None;
			} else {
				idx-1 as usize
			}
		};

		let log_offset = self.0[index].0;
		let size = self.0[index].1;
		let phys_offset = self.0[index].2[0].1;

		if log >= log_offset && log < log_offset + size {
			Some(phys_offset + (log - log_offset))
		} else {
			None
		}
	}
}
