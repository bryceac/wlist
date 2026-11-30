use clap::Parser;
use wlitem::Item;
use std::collections::HashMap;

use crate::shared::real_path;
use crate::database::{ create_database_if_not_exists, update_or_add_item };
use calamine::{ Data, open_workbook, Ods, Xlsx, Reader };

#[derive(Parser)]
#[clap(version = "0.2.1", author = "Bryce Campbell <tonyhawk2100@gmail.com>", about = "import wishlist.", long_about = "import items to the wishlist.\r\n\r\nUnlike the export command, only two formats are supported, which are as follows:\r\n\r\n* JSON (imports item details and notes)\r\n* TSV (only imports item details).\r\n\r\nIf the imported data contains items that already exist, they will be updated.\r\n\r\nHowever, notes in a JSON file will not be updated and will be added as new notes.\r\n\r\nImports are done based on file extension, with TSV being the default.")]
pub struct Import {
    #[clap(default_value = "~/wishlist/gift_registry.db", help = "the path to the wishlist database")]
    pub file_path: String,

    #[clap(long, short, help = "the file to import data from.")]
    pub input_file: String
}

impl Import {
    pub fn run(&self) {
        create_database_if_not_exists(&self.file_path);
        let origin_path = real_path(&self.input_file);
        
        let items = match origin_path {
            ref p if p.ends_with(".json") => if let Ok(decoded_items) = Item::from_file(p) {
                decoded_items
            } else {
                vec![]
            },
            ref p if p.ends_with(".ods") => items_from_ods(&origin_path),
            ref p if p.ends_with(".xlsx") => items_from_xlsx(&origin_path),
            _ => if let Ok(decoded_items) = Item::from_tsv_file(&origin_path) {
                decoded_items
            } else {
                vec![]
            }
        };

        for (index, item) in items.iter().enumerate() {
            println!("Importing entry {} of {}", index+1, items.len());
            update_or_add_item(&self.file_path, &item);
        }
    }
}

fn items_from_ods(p: &str) -> Vec<Item> {
    let mut items: Vec<Item> = vec![];
    let mut workbook: Ods<_> = open_workbook(p).expect("Could not read workbook");
    let wishlist = workbook.worksheet_range("Wishlist").expect("Wishlist sheet not found.");

    for (row_index, row) in wishlist.rows().enumerate() {
        if row_index == 0 {
            continue;
        } else {
            items.push(item_from_row(&row));
        }
    }

    if let Ok(note_sheet) = workbook.worksheet_range("Notes") {
        let link_sheet = workbook.worksheet_range("Links").expect("Notes should be linked to items if provided.");
        let mut notes: Vec<String> = vec![];
        let mut associations: HashMap<String, Vec<u32>> = HashMap::new();

        for row in note_sheet.rows() {
            if let Some(data) = row.first() {
                if let Data::String(note) = data {
                    notes.push(note.to_owned());
                }
            }
        }

        for (row_index, row) in link_sheet.rows().enumerate() {
            if row_index == 0 {
                continue;
            } else {
                let association = ods_note_association(row);

                let key = association.keys().clone().nth(0).unwrap();

                if let Some(note_ids) = associations.get_mut(key) {
                    note_ids.append(&mut association.get(key).unwrap().clone());
                } else {
                    associations.insert(key.to_string(), association.get(key).unwrap().to_vec());
                }
            }
        }

        for key in associations.keys() {
            if let Some(item) = items.iter_mut().find(|i| i.id == *key) {
                if let Some(note_ids) = associations.get(key) {
                    for note_id in note_ids {
                        item.notes.push(notes[*note_id as usize].clone());
                    }
                }
            }
        }
    }

    items
}

fn item_from_row(row: &[Data]) -> Item {
    let mut builder = Item::builder();

    for (column_index, data) in row.iter().enumerate() {
        match column_index {
            0 => if let Data::String(item_id) = data {
                builder.set_id(&item_id);
            },
            1 => if let Data::String(name) = data {
                builder.set_name(&name);
            },
            2 => if let Data::Int(quantity) = data {
                builder.set_quantity(*quantity as u32);
            },
            3 => if let Data::String(priority) = data {
                builder.set_priority(&priority);
            },
            4 => if let Data::String(url) = data {
                builder.set_url(&url);
            },
            _ => ()
        }
    }

    builder.build()
}

fn ods_note_association(row: &[Data]) -> HashMap<String, Vec<u32>> {
    let mut links: HashMap<String, Vec<u32>> = HashMap::new();
    let mut item_id = String::default();

    for (column_index, data) in row.iter().enumerate() {
        match column_index {
            0 => if let Data::String(id) = data {
                item_id = id.to_string();
            },
            1 => if let Data::Float(note_id) = data {
                links.insert(item_id.clone(), vec![(note_id.round() as u32) -1]);
            },
            _ => ()
        }
    }

    links
}

fn xlsx_note_association(row: &[Data]) -> HashMap<String, Vec<u32>> {
    let mut links: HashMap<String, Vec<u32>> = HashMap::new();
    let mut item_id = String::default();

    for (column_index, data) in row.iter().enumerate() {
        
        match column_index {
            0 => if let Data::String(id) = data {
                item_id = id.to_string();
            },
            1 => if let Data::String(note_id_string) = data {
                if let Ok(note_id) = note_id_string.parse::<u32>() {
                    links.insert(item_id.clone(), vec![note_id-1]);
                }
            },
            _ => ()
        }
    }

    links
}

fn items_from_xlsx(p: &str) -> Vec<Item> {
    let mut items: Vec<Item> = vec![];
    let mut workbook: Xlsx<_> = open_workbook(p).expect("Could not read workbook");
    let wishlist = workbook.worksheet_range("Wishlist").expect("Wishlist sheet not found.");

    for (row_index, row) in wishlist.rows().enumerate() {
        if row_index == 0 {
            continue;
        } else {
            items.push(item_from_row(&row));
        }
    }

    if let Ok(note_sheet) = workbook.worksheet_range("Notes") {
        let link_sheet = workbook.worksheet_range("Links").expect("Notes should be linked to items if provided.");
        let mut notes: Vec<String> = vec![];
        let mut associations: HashMap<String, Vec<u32>> = HashMap::new();

        for row in note_sheet.rows() {
            if let Some(data) = row.first() {
                if let Data::String(note) = data {
                    notes.push(note.to_owned());
                }
            }
        }

        for (row_index, row) in link_sheet.rows().enumerate() {
            if row_index == 0 {
                continue;
            } else {
                let association = xlsx_note_association(row);

                let key = association.keys().clone().nth(0).unwrap();

                if let Some(note_ids) = associations.get_mut(key) {
                    note_ids.append(&mut association.get(key).unwrap().clone());
                } else {
                    associations.insert(key.to_string(), association.get(key).unwrap().to_vec());
                }
            }
        }

        for key in associations.keys() {
            if let Some(item) = items.iter_mut().find(|i| i.id == *key) {
                if let Some(note_ids) = associations.get(key) {
                    for note_id in note_ids {
                        item.notes.push(notes[*note_id as usize].clone());
                    }
                }
            }
        }
    }

    items
}
