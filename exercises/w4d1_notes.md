1. Who owns the value? - who created it or where it was passed, not borrowed. Ownership can move. The original creator
   isn’t necessarily the current owner.
2. Which values borrow from it? - mutable (only one at a time) and read-only (as many as you wish). Borrowing rules
   apply together: many shared references or one exclusive mutable reference. “As many read-only references as you wish”
   needs that qualification.
3. How long will those borrowed values be used? - Only as long as a value itself exists. Lifetimes describe validity,
   not an extension of existence. In longer_text, 'a describes a common borrowing period supported by both inputs. It
   doesn’t force their owners to have identical lifetimes or keep either value alive.

pub fn sample_row<T: TerrainSource>(source: &T, world_y: i32, start_x: i32, width: usize,
) -> Vec<BlockType>
here source value is borrowed, else function args are copied

pub fn select_blocks<F>(blocks: &[BlockType], predicate: F) -> Vec<BlockType>
where F: Fn (BlockType) -> bool, here blocks are borrowed, and select block owns predicate

fn text_to_vec_and_hash_map<'a>(s: &'a str) -> VecAndHashMap<'a>
here values are borrowed, lifetime specified cause VecAndHashMap will contain borrowed values, so it can exist only as
long as exist values it contains

fn first_word (text: &str) -> Option<&str> { // Return the first whitespace-separated word, borrowing from text. }

fn longer_text<'a>(left: &'a str, right: &'a str) -> &'a str { // Return the input with the greater byte length; choose
left on a tie. } here first_word dont need lifetime annotation cause it depends on one value, rust can resolve it in
second example, it can return both references, so function explicitly says that it can work only as long as both values
exists, so it needs to be defined by programmer

4. Observe the lifetime boundary Here in case of error it will return reference for value from scope, where this value
   dont exist, so it will be an error
