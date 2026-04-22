#[cfg_attr(mobile, tauri::mobile_entry_point)]
mod subject;
mod tests;
use crate::subject::Subject;
use crate::subject::topic::Topic;


pub fn run() {
    let mut subject = Subject::new(1,1,String::from("Rust"));
    let topic = Topic::new(3,3,String::from("Modules"));
    match subject.root {
        None => {},
        Some(ref mut root) => {
            root.add_subtopic(topic.clone());
            root.remove_subtopic(topic.id);
        }
    };
    subject.save();
    let subject2 = Subject::load();
    println!("{:?}", subject2.unwrap().root);
    
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
