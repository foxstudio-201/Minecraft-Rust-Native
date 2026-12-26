//! Original Java 26.4.1 wet oak fence/stair representative states. Dynamic
//! connection/shape properties are resolved exactly as dry aliases; the
//! explicit waterlogged property stays in the saved Native source registry ID.
use crate::world::*;
use crate::source_catalog::BLOCK_BASE;
pub const FENCE_WET:NativeId=BLOCK_BASE+9077;
// Facing order NORTH EAST SOUTH WEST, then the top half, matching the Native
// stair aliases. These are exact original source straight wet registry IDs.
pub const STAIRS_WET:[NativeId;8]=[BLOCK_BASE+5473,BLOCK_BASE+5533,BLOCK_BASE+5493,BLOCK_BASE+5513,BLOCK_BASE+5463,BLOCK_BASE+5523,BLOCK_BASE+5483,BLOCK_BASE+5503];
pub fn is_wet(b:NativeId)->bool{b==FENCE_WET||STAIRS_WET.contains(&b)}
pub fn is_fence(b:NativeId)->bool{b==FENCE||b==FENCE_WET}
pub fn stair(b:NativeId)->Option<(usize,bool)>{STAIRS_WET.iter().position(|&v|v==b).map(|n|(n%4,n>=4))}
pub fn wet_stair(f:usize,top:bool)->NativeId{STAIRS_WET[f+if top{4}else{0}]}
pub fn with_water(b:NativeId,wet:bool)->Option<NativeId>{if is_fence(b){return Some(if wet{FENCE_WET}else{FENCE})}let(f,top)=crate::world::stair_state(b)?;Some(if wet{wet_stair(f,top)}else{crate::world::stair_id(f,top)})}
pub fn state_id(s:&crate::palette::State)->Option<NativeId>{if !matches!(s.name.as_str(),"minecraft:oak_fence"|"minecraft:oak_stairs"){return None}if s.properties.get("waterlogged").map(String::as_str)!=Some("true"){return None}crate::source_catalog::installed().ok()?.source_block_id(s).filter(|&b|is_wet(b))}