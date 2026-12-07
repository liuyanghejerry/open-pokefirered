//! Authored NEW GAME defaults; saved games and explicit map previews retain their state.
#[derive(serde::Deserialize,Debug)]
pub struct Identity { pub name:String, pub rival:String, pub female:bool }
#[derive(serde::Deserialize,Debug)]
pub struct Spawn { pub map:String, pub x:i32, pub y:i32, pub facing:String }
#[derive(serde::Deserialize,Debug)]
pub struct PartyMon { pub species:String, pub level:u8, pub moves:Vec<String>, pub held_item:String }
#[derive(serde::Deserialize,Debug)]
pub struct Stock { pub item:String, pub quantity:u16 }
#[derive(serde::Deserialize,Debug)]
pub struct StoryFlag { pub name:String, pub value:bool }
#[derive(serde::Deserialize,Debug)]
pub struct StoryVar { pub name:String, pub value:u16 }
#[derive(serde::Deserialize,Debug,Default)]
pub struct Story { pub flags:Vec<StoryFlag>, pub vars:Vec<StoryVar> }
#[derive(serde::Deserialize,Debug)]
pub struct StorageBox { pub name:String, pub wallpaper:u8 }
#[derive(serde::Deserialize,Debug)]
pub struct Settings { pub enabled:bool, pub intro:String, pub identity:Identity, pub spawn:Spawn, pub money:u32, pub coins:u32, pub party:Vec<PartyMon>, pub bag:Vec<Stock>, pub pc_items:Vec<Stock>, #[serde(default)] pub story:Story, #[serde(default)] pub storage_boxes:Vec<StorageBox> }
pub fn settings()->&'static Settings {
    #[derive(serde::Deserialize)]struct File { settings:Settings }
    static VALUE:std::sync::OnceLock<Settings>=std::sync::OnceLock::new();
    VALUE.get_or_init(||{
        let raw = include_str!("../../../assets/editor/new-game.json");
        if raw.contains("\"enabled\": false") || raw.contains("\"enabled\":false") {
            return Settings {
                enabled: false,
                intro: String::new(),
                identity: Identity { name: String::new(), rival: String::new(), female: false },
                spawn: Spawn { map: String::new(), x: 0, y: 0, facing: String::new() },
                money: 3000,
                coins: 0,
                party: Vec::new(),
                bag: Vec::new(),
                pc_items: Vec::new(),
                story: Story::default(),
                storage_boxes: Vec::new(),
            };
        }
        serde_json::from_str::<File>(raw).expect("validated new-game settings").settings
    })
}
