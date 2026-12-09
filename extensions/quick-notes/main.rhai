// Quick Notes: notes typed into the side panel, saved to notes.txt in the
// extension's own folder ("files"); typing needs "input".
fn save() {
    let text = "";
    for n in this.notes { text += n + "\n"; }
    file_write("notes.txt", text);
}
fn tidy(line) {
    let t = line;
    t.trim();
    t
}
fn on_event(e) {
    if e.kind == "start" {
        this.notes = [];
        this.note = "";
        if "notes.txt" in file_list() {
            for line in file_read("notes.txt").split("\n") {
                let t = tidy(line);
                if t != "" { this.notes.push(t); }
            }
        }
    }
    if e.kind == "submit" && e.id == "new" {
        let text = tidy(e.value);
        if text != "" && this.notes.len() < 50 {
            this.notes.insert(0, text);
            this.save();
        }
    }
    if e.kind == "click" && e.id.starts_with("del-") {
        let i = parse_int(e.id.sub_string(4));
        if i >= 0 && i < this.notes.len() {
            this.notes.remove(i);
            this.save();
        }
    }
    if e.kind == "click" && e.id == "import" {
        pick_file();
    }
    if e.kind == "picked" {
        let n = 0;
        for line in picked_read(e.file).split("\n") {
            let t = tidy(line);
            if t != "" && n < 10 && this.notes.len() < 50 {
                this.notes.push(t);
                n += 1;
            }
        }
        this.save();
    }
}
fn render(section) {
    let rows = [
        #{ type: "input", id: "new", value: "", hint: "Type a note, then Enter" },
        #{ type: "space", size: 4 }
    ];
    if this.notes.is_empty() {
        rows.push(#{ type: "text", text: "No notes yet.", style: "small" });
    }
    let i = 0;
    for n in this.notes {
        rows.push(#{ type: "row", children: [
            #{ type: "text", text: n },
            #{ type: "button", id: `del-${i}`, label: "Delete" }
        ] });
        i += 1;
    }
    rows.push(#{ type: "space", size: 6 });
    rows.push(#{ type: "button", id: "import", label: "Import from a text file" });
    rows
}
