use crate::model::telegram::dialogs::Dialogs;

pub fn show_dialogs(snapshot: &Dialogs) {
    println!("Dialogs:");

    println!("  Users:");
    for (id, info) in &snapshot.users {
        println!("  - {id:?}: {info:?}")
    }

    println!("  ---  \n");

    println!("  Groups:");
    for (id, info) in &snapshot.groups {
        println!("  - {id:?}: {info:?}")
    }

    println!("  ---  \n");

    println!("  Channels:");
    for (id, info) in &snapshot.channels {
        println!("  - {id:?}: {info:?}")
    }
}
