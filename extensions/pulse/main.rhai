// Pulse: CPU, memory and battery. Reads device data (the "device"
// permission) every few seconds while it's on.
fn on_event(e) {
    if e.kind == "start" {
        this.every = 2;
        this.paused = false;
        this.peak = 0.0;
    }
    if e.kind == "click" && e.id == "pause" {
        this.paused = !this.paused;
    }
    if e.kind == "click" && e.id == "reset" {
        this.peak = 0.0;
    }
    if !this.paused {
        this.cpu = cpu();
        this.mem = memory();
        this.bat = battery();
        if this.cpu > this.peak { this.peak = this.cpu; }
        set_timer(this.every * 1000);
    } else {
        clear_timer();
    }
}
fn pct(x) { `${x.round()}%` }
fn render(section) {
    if section == "pill" {
        return [
            #{ type: "text", text: "CPU", style: "small" },
            #{ type: "text", text: pct(this.cpu), style: "title" },
            #{ type: "bar", value: this.cpu / 100.0 }
        ];
    }
    let rows = [
        #{ type: "text", text: "Pulse", style: "title" },
        #{ type: "value", label: "CPU", value: pct(this.cpu) },
        #{ type: "bar", value: this.cpu / 100.0 },
        #{ type: "value", label: "Highest", value: pct(this.peak) },
        #{ type: "value", label: "Memory", value: `${this.mem.used_gb} of ${this.mem.total_gb} GB` },
        #{ type: "bar", value: this.mem.percent / 100.0 }
    ];
    if this.bat != () {
        let state = if this.bat.charging { "charging" } else { "on battery" };
        rows.push(#{ type: "value", label: "Battery", value: `${pct(this.bat.percent)} ${state}` });
        rows.push(#{ type: "bar", value: this.bat.percent / 100.0 });
    }
    rows.push(#{ type: "space", size: 6 });
    rows.push(#{ type: "row", children: [
        #{ type: "button", id: "pause", label: if this.paused { "Resume" } else { "Pause" } },
        #{ type: "button", id: "reset", label: "Reset highest" }
    ] });
    rows
}
