use std::collections::HashMap;

struct UserProfile {
    authority: String,
    username: String,
    notes_count: u64,
}

struct Notes {
    authority: String,
    id: u64,
    title: String,
    content: String,
}

fn get_user_profile_key(user_authority: &String) -> String {
    return format!("{}_user_profile", user_authority);
}

fn get_note_key(user_authority: &String, note_id: u64) -> String {
    return format!("{}_note_{}", user_authority, note_id);
}

fn create_user(signer: String, username: String, user_db: &mut HashMap<String, UserProfile>) {
    println!("CREATE USER");

    let user_profile_key = get_user_profile_key(&signer);

    if user_db.contains_key(&user_profile_key) {
        println!("Error: User profile already exists.\n");
        return;
    }

    let new_profile = UserProfile {
        authority: signer.clone(),
        username: username,
        notes_count: 0,
    };

    user_db.insert(user_profile_key, new_profile);
    println!("Success: User profile created for {}.\n", signer);
}

fn create_note(
    signer: String,
    title: String,
    content: String,
    user_db: &mut HashMap<String, UserProfile>,
    notes_db: &mut HashMap<String, Notes>,
) {
    println!("Create Notes");

    let user_profile_key = get_user_profile_key(&signer);

    if let Some(profile) = user_db.get_mut(&user_profile_key) {
        let new_note_id = profile.notes_count + 1;

        let new_notes = Notes {
            authority: signer.clone(),
            id: new_note_id,
            title: title,
            content: content,
        };

        let note_key = get_note_key(&signer, new_note_id);
        notes_db.insert(note_key, new_notes);

        profile.notes_count += 1;
        println!("Success: Notes #{} created.\n", new_note_id);
    }
}

fn update_note(
    signer: String,
    note_id: u64,
    new_content: String,
    note_db: &mut HashMap<String, Notes>,
) {
    let note_key = get_note_key(&signer, note_id);

    if let Some(note) = note_db.get_mut(&note_key) {
        if note.authority == signer {
            note.content = new_content;
            println!("Success: Note updated.\n");
        } else {
            println!("Error: You are not the owner of this note.\n");
        }
    } else {
        println!("Error: Note not found.\n");
    }
}

fn delete_note(signer: String, note_id: u64, note_db: &mut HashMap<String, Notes>) {
    let note_key = get_note_key(&signer, note_id);

    if let Some(note) = note_db.get(&note_key) {
        if note.authority == signer {
            note_db.remove(&note_key);
            println!("Success: Note deleted.\n");
        } else {
            println!("Error: You are not the owner of this note.\n");
        }
    } else {
        println!("Error: Note not found.\n");
    }
}

fn print_user_notes(
    user_authority: &String,
    user_db: &HashMap<String, UserProfile>,
    note_db: &HashMap<String, Notes>,
) {
    println!("--- ACTION: READ ALL NOTES for '{}' ---", user_authority);
    let user_profile_key = get_user_profile_key(user_authority);

    if let Some(profile) = user_db.get(&user_profile_key) {
        println!(
            "(User '{}' has created a total of {} notes)",
            profile.username, profile.notes_count
        );

        let mut notes_found = 0;
        for i in 1..=profile.notes_count {
            let note_key = get_note_key(user_authority, i);
            if let Some(note) = note_db.get(&note_key) {
                notes_found += 1;
                println!(
                    "  -> Note ID: {}, Title: '{}', Content: '{}', authority: {}",
                    note.id, note.title, note.content, note.authority
                );
            }
        }
        if notes_found == 0 {
            println!("  (User has no active notes to display)");
        }
        println!("");
    } else {
        println!("Error: Could not find user profile.\n");
    }
}

fn main() {
    let mut user_profiles: HashMap<String, UserProfile> = HashMap::new();
    let mut notes: HashMap<String, Notes> = HashMap::new();

    let p1 = "p1".to_string();
    let p2 = "p2_wallet_address".to_string();

    create_user(p1.clone(), "p1".to_string(), &mut user_profiles);
    create_note(
        p1.clone(),
        "Work Reminders".to_string(),
        "Finish report".to_string(),
        &mut user_profiles,
        &mut notes,
    );

    print_user_notes(&p1, &user_profiles, &notes)
}
