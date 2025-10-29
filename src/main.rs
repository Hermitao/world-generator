use rand::random;
use std::thread;
use std::time::Duration;
use std::io::{self, Write};

#[derive(Debug, Clone, Copy)]
struct Tile {
        x:u8,
	y:u8,
	tile_type:TileType,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum TileType {
	Grass,
	Water,
}	

#[derive(Debug)]
struct World {
	name:String,
	tiles:[Tile; 16*16],
}

fn random_tile_type() -> TileType {
	if random() {
		TileType::Water
	} else {
		TileType::Grass
	}
}	

fn main() {	
	let mut tiles:[Tile; 16*16] = [Tile {		x:0,		y:0,
		tile_type:TileType::Grass,
	}; 16*16];
	for i in 0..16 {
		for j in 0..16 {
			tiles[i*16+j].x=j as u8;				
			tiles[i*16+j].y=i as u8;			
			let random_type = random_tile_type();
			tiles[i*16+j].tile_type = random_type;
			print!("{}",if random_type==TileType::Grass {"#"}else {"="});
			io::stdout().flush().unwrap();
			//thread::sleep(Duration::from_millis(20));
		}
		print!("\n");
	};
	let world = World {
		name:String::from("Middle Earth"),
		tiles:tiles,
	};		
				
//	println!("world is {:?}", world);
}
