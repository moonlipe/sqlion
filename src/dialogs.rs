//! Dialog windows: connection, export, import, preferences, history, parameters, help.
use crate::app::{App, NavSel};
use crate::shared::*;
use crate::db::*;
use crate::export::{self, CsvOptions, ExportOptions, Format};
use crate::store;
use crate::icons::Icon;
use crate::tabs::*;
use egui::{Color32, RichText};

/// (name, value) pairs of the parameters and variables asked before running
type Pairs = Vec<(String, String)>;

pub enum Dialog {
    Conn { cfg: Box<ConnConfig>, is_new: bool, msg: Option<Result<String, String>>, pass: String },
    Export { conn: String, sql: String, rows: Option<QueryResult>, opts: Box<ExportOptions>, dir: String, file: String, to_clipboard: bool, msg: Option<Result<String, String>> },
    Import { conn: String, schema: String, table: String, path: String, delim: String, header: bool, create: bool, msg: Option<Result<String, String>> },
    Text { title: String, text: String },
    Params { tab: u64, names: Vec<String>, vals: Vec<String>, stmts: Vec<String>, new_tab: bool },
    ConfirmRun { tab: u64, stmts: Vec<String>, new_tab: bool, env: String },
    ConfirmExit,
    Prefs,
    History { filter: String },
    ConfirmDelete(String),
    Password { conn: String, pass: String, remember: bool },
    ConfirmDisconnect { conn: String, reconnect: bool, rows: u64 },
    Git { msg: String, output: String, avail: bool, repo: bool, branch: String, changed: usize, dir: std::path::PathBuf },
    NewProject { name: String, dir: String, dir_edited: bool, msg: Option<String> },
    OpenProject { dir: String, msg: Option<String> },
    ConvertDefault { name: String, dir: String, dir_edited: bool, msg: Option<String> },
    Folder { project: String, old: Option<String>, name: String, msg: Option<String> },
    ConfirmAutoCommit { conn: String, stmts: usize, rows: u64, dont_ask: bool },
    RenameProject { id: String, name: String, msg: Option<String> },
    DeleteProject { id: String, msg: Option<String> },
    RemoveProject { id: String, rows: u64 },
    ExportBundle(Box<crate::bundle_dialogs::ExportState>),
    ImportBundle(Box<crate::bundle_dialogs::ImportState>),
    RenameScript { path: std::path::PathBuf, name: String, msg: Option<String> },
    DeleteScript(std::path::PathBuf),
    About,
}

fn status_label(ui: &mut egui::Ui, m: &Option<Result<String, String>>) {
    if let Some(m) = m {
        match m {
            Ok(v) => ui.colored_label(Color32::from_rgb(40, 150, 70), v.as_str()),
            Err(e) => ui.colored_label(Color32::from_rgb(210, 60, 60), e.as_str()),
        };
    }
}

impl App {
    /// Turns a request from the tabs into an open dialog.
    pub fn dialog_request(&mut self, r: Req) {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        match r {
            Req::Export { conn, sql, name, rows } => {
                let opts = ExportOptions { table_name: name.clone(), ..Default::default() };
                // file name pattern ${table}_${timestamp}
                let file = crate::constants::EXPORT_FILE_PATTERN.replace("${table}", &name).replace("${timestamp}", &chrono::Local::now().format("%Y%m%d%H%M%S").to_string());
                self.dialog = Some(Dialog::Export { conn, sql, rows, opts: Box::new(opts), dir: home, file, to_clipboard: false, msg: None });
            }
            Req::ExportWith { conn, sql, opts, dir, file } => {
                self.dialog = Some(Dialog::Export { conn, sql, rows: None, opts, dir, file, to_clipboard: false, msg: None });
            }
            Req::Import { conn, schema, table } => {
                self.dialog = Some(Dialog::Import { conn, schema, table, path: format!("{}/", home), delim: ",".into(), header: true, create: true, msg: None });
            }
            Req::GenSql { title, text } => self.dialog = Some(Dialog::Text { title, text }),
            Req::ViewValue(v) => {
                let text = serde_json::from_str::<serde_json::Value>(&v)
                    .ok()
                    .filter(|j| j.is_object() || j.is_array())
                    .and_then(|j| serde_json::to_string_pretty(&j).ok())
                    .unwrap_or(v);
                self.dialog = Some(Dialog::Text { title: "Valor da célula".into(), text });
            }
            Req::EditConn(id) => {
                if let Some(c) = self.sh.cfg(&id).cloned() {
                    let pass = store::deobfuscate(&c.password);
                    self.dialog = Some(Dialog::Conn { cfg: Box::new(c), is_new: false, msg: None, pass });
                }
            }
            Req::NewConnIn(project) => {
                let mut c = ConnConfig::new(Kind::Sqlite);
                c.project = project;
                c.set_mode(TxMode::from_auto_commit(self.sh.store.prefs.default_auto_commit));
                self.dialog = Some(Dialog::Conn { cfg: Box::new(c), is_new: true, msg: None, pass: String::new() });
            }
            Req::NewConn => {
                let mut c = ConnConfig::new(Kind::Sqlite);
                c.set_mode(TxMode::from_auto_commit(self.sh.store.prefs.default_auto_commit));
                self.dialog = Some(Dialog::Conn { cfg: Box::new(c), is_new: true, msg: None, pass: String::new() });
            }
            Req::DeleteConn(id) => self.dialog = Some(Dialog::ConfirmDelete(id)),
            Req::Params { tab, names, stmts, new_tab } => {
                let vals = names.iter().map(|n| self.sh.param_vals.iter().find(|(k, _)| k == n).map(|x| x.1.clone()).unwrap_or_default()).collect();
                self.dialog = Some(Dialog::Params { tab, names, vals, stmts, new_tab });
            }
            Req::ConfirmRun { tab, stmts, new_tab, env } => self.dialog = Some(Dialog::ConfirmRun { tab, stmts, new_tab, env }),
            _ => {}
        }
    }

    pub fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.dialog.take() else {
            self.last_dialog_disc = None;
            return;
        };
        let disc = std::mem::discriminant(&d);
        let just_opened = self.last_dialog_disc != Some(disc);
        self.last_dialog_disc = Some(disc);
        let popup_open = egui::Popup::is_any_open(ctx);
        let capturing_sc = ctx.data(|d| d.get_temp::<Option<crate::store::ShortcutAction>>(egui::Id::new("sc_capturing"))).flatten().is_some();
        let esc_pressed = !popup_open && !capturing_sc && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        let mut keep = true;
        match &mut d {
            Dialog::Conn { cfg, is_new, msg, pass } => {
                let mut open = true;
                let title = if *is_new { "Nova conexão" } else { "Editar conexão" };
                let save_shortcut = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter));
                let mut save = save_shortcut;
                let show_pass_id = egui::Id::new("conn_show_pass");
                let mut show_pass = ctx.data(|d| d.get_temp::<bool>(show_pass_id).unwrap_or(false));
                win_sized(ctx, title, [680.0, 620.0]).open(&mut open).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    // Live Connection Badge Context Strip (Stitch Header Pill)
                    egui::Frame::new()
                        .fill(pl.panel)
                        .stroke(egui::Stroke::new(1.0, pl.border))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (rc, _) = ui.allocate_exact_size(egui::vec2(30.0, 20.0), egui::Sense::hover());
                                crate::icons::conn_badge(ui.painter(), rc, &cfg.badge_style());
                                ui.label(RichText::new(cfg.display_name()).strong().color(pl.text));
                                let env_col = match cfg.conn_type {
                                    crate::constants::ConnType::Prod => pl.warn,
                                    crate::constants::ConnType::Test => pl.accent,
                                    crate::constants::ConnType::Dev => pl.ok,
                                };
                                crate::icons::chip(ui, None, cfg.conn_type.label(), env_col);
                            });
                        });
                    ui.add_space(8.0);
                    egui::ScrollArea::both().auto_shrink([false, false]).max_height(ctx.content_rect().height() * 0.66).show(ui, |ui| {
                        crate::icons::section_card_header(ui, "Banco & Destino", "Motor, servidor, credenciais e TLS", |ui| {
                            ui.label(RichText::new("Tipo de banco").strong().color(pl.text));
                            ui.add_space(4.0);
                            // 6 Primary Engine Tiles (Stitch Grid)
                            ui.horizontal_wrapped(|ui| {
                                for p in PRESETS.iter().take(6) {
                                    let is_sel = cfg.flavor == p.name || (cfg.flavor.is_empty() && cfg.kind == p.kind && p.name == p.kind.label());
                                    let mut preview_cfg = ConnConfig::new(p.kind);
                                    preview_cfg.flavor = p.name.to_string();
                                    let bs = preview_cfg.badge_style();
                                    if crate::icons::selectable_tile(ui, Some(&bs), None, p.name, is_sel, egui::vec2(96.0, 50.0)).clicked() {
                                        cfg.kind = p.kind;
                                        cfg.flavor = p.name.to_string();
                                        cfg.port = p.port;
                                        cfg.user = p.user.to_string();
                                    }
                                }
                            });
                            // Extra compatible flavors dropdown
                            let current = if cfg.flavor.is_empty() { cfg.kind.label().to_string() } else { cfg.flavor.clone() };
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Sabor / variante compatível:").small().color(pl.weak));
                                egui::ComboBox::from_id_salt("kind").selected_text(current).width(220.0).show_ui(ui, |ui| {
                                    for p in PRESETS {
                                        if ui.selectable_label(cfg.flavor == p.name || (cfg.flavor.is_empty() && cfg.kind == p.kind && p.name == p.kind.label()), p.name).clicked() {
                                            cfg.kind = p.kind;
                                            cfg.flavor = p.name.to_string();
                                            cfg.port = p.port;
                                            cfg.user = p.user.to_string();
                                        }
                                    }
                                });
                            });
                            ui.add_space(8.0);
                            if cfg.kind == Kind::Sqlite {
                                ui.label(RichText::new("Arquivo do banco SQLite").strong().color(pl.text));
                                ui.add(egui::TextEdit::singleline(&mut cfg.database).font(egui::TextStyle::Monospace).hint_text("/caminho/para/banco.sqlite").desired_width(f32::INFINITY));
                            } else {
                                // Host + Port side-by-side
                                ui.columns(2, |cols| {
                                    cols[0].label(RichText::new(if cfg.kind == Kind::Mongo { "Servidor ou URI" } else { "Servidor / Host" }).strong().color(pl.text));
                                    cols[0].add(egui::TextEdit::singleline(&mut cfg.host).font(egui::TextStyle::Monospace).hint_text("localhost").desired_width(f32::INFINITY));
                                    cols[1].label(RichText::new("Porta").strong().color(pl.text));
                                    let mut p = cfg.port as u32;
                                    cols[1].add(egui::DragValue::new(&mut p).range(1..=65535));
                                    cfg.port = p as u16;
                                });
                                ui.add_space(6.0);
                                // Database + User + Password in 3 columns
                                ui.columns(3, |cols| {
                                    cols[0].label(RichText::new("Banco de dados").strong().color(pl.text));
                                    cols[0].add(egui::TextEdit::singleline(&mut cfg.database).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                    cols[1].label(RichText::new("Usuário").strong().color(pl.text));
                                    cols[1].add(egui::TextEdit::singleline(&mut cfg.user).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                    cols[2].label(RichText::new("Senha").strong().color(pl.text));
                                    cols[2].horizontal(|ui| {
                                        ui.add(egui::TextEdit::singleline(pass).password(!show_pass).desired_width((ui.available_width() - 56.0).max(60.0)));
                                        if ui.small_button(if show_pass { "Ocultar" } else { "Mostrar" }).clicked() {
                                            show_pass = !show_pass;
                                        }
                                    });
                                });
                            }
                            if cfg.kind == Kind::SqlServer {
                                crate::icons::setting_row(
                                    ui,
                                    "Criptografia / TLS (SQL Server)",
                                    if cfg.mssql_encryption == crate::db::MsEncryption::Off {
                                        "Atenção: tráfego e credenciais seguem sem criptografia."
                                    } else {
                                        "Automático tenta TLS moderno e faz fallback para TLS 1.0+ em servidores legados."
                                    },
                                    true,
                                    |ui| {
                                        egui::ComboBox::from_id_salt("mssql_encryption").selected_text(cfg.mssql_encryption.label()).show_ui(ui, |ui| {
                                            for e in crate::db::MsEncryption::ALL {
                                                ui.selectable_value(&mut cfg.mssql_encryption, e, e.label());
                                            }
                                        });
                                    },
                                );
                            }
                        });
                        ui.add_space(10.0);
                        crate::icons::section_card_header(ui, "Organização & Segurança", "Agrupamento, ambiente e comportamento de commit", |ui| {
                            ui.columns(2, |cols| {
                                cols[0].label(RichText::new("Nome da conexão").strong().color(pl.text));
                                let hint = cfg.display_name();
                                cols[0].add(egui::TextEdit::singleline(&mut cfg.name).hint_text(hint).desired_width(f32::INFINITY));
                                cols[1].label(RichText::new("Pasta").strong().color(pl.text));
                                cols[1].add(egui::TextEdit::singleline(&mut cfg.folder).hint_text("(opcional)").desired_width(f32::INFINITY));
                            });
                            ui.add_space(8.0);
                            ui.columns(2, |cols| {
                                cols[0].label(RichText::new("Ambiente").strong().color(pl.text));
                                let before_t = cfg.conn_type;
                                crate::icons::seg_track(&mut cols[0], |ui| {
                                    for t in crate::constants::ConnType::ALL {
                                        let tint = if t == crate::constants::ConnType::Prod { Some(pl.warn) } else { None };
                                        if crate::icons::seg_item(ui, t.label(), cfg.conn_type == t, tint).clicked() {
                                            cfg.conn_type = t;
                                        }
                                    }
                                });
                                if before_t != cfg.conn_type {
                                    cfg.set_mode(TxMode::from_auto_commit(cfg.conn_type.auto_commit()));
                                }
                                cols[1].label(RichText::new("Modo de transação").strong().color(pl.text));
                                let cur_m = cfg.mode();
                                let mut next_m = cur_m;
                                crate::icons::seg_track(&mut cols[1], |ui| {
                                    for t in TxMode::ALL {
                                        let tint = if t == TxMode::Manual { Some(pl.warn) } else { None };
                                        if crate::icons::seg_item(ui, t.label(), cur_m == t, tint).clicked() {
                                            next_m = t;
                                        }
                                    }
                                });
                                if next_m != cur_m {
                                    cfg.set_mode(next_m);
                                }
                                if cfg.mode() == TxMode::Auto {
                                    cols[1].label(RichText::new("Auto confirma cada instrução imediatamente.").small().color(pl.warn));
                                }
                            });
                            crate::icons::setting_row(
                                ui,
                                "Conexão somente leitura",
                                "Bloqueia instruções INSERT, UPDATE, DELETE e DDL neste espaço de trabalho.",
                                true,
                                |ui| {
                                    crate::icons::toggle_switch(ui, &mut cfg.read_only);
                                },
                            );
                        });
                        ui.add_space(10.0);
                        crate::icons::section_card_header(ui, "Aparência", "Cor do distintivo e ícone na árvore e nas abas", |ui| {
                            appearance_editor(ui, cfg);
                        });
                    });
                    ctx.data_mut(|d| d.insert_temp(show_pass_id, show_pass));
                    ui.add_space(4.0);
                    egui::Frame::new()
                        .fill(pl.panel)
                        .stroke(egui::Stroke::new(1.0, pl.border))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                if crate::icons::secondary_btn(ui, "Testar conexão").clicked() {
                                    let mut t = (**cfg).clone();
                                    t.password = store::obfuscate(pass);
                                    *msg = Some(Shared::test(&t));
                                }
                                status_label(ui, msg);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if crate::icons::primary(ui, Icon::Check, "Salvar conexão (Ctrl+Enter)").clicked() {
                                        save = true;
                                    }
                                    if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                                        keep = false;
                                    }
                                });
                            });
                        });
                });
                if save {
                    let mut c = (**cfg).clone();
                    c.password = store::obfuscate(pass);
                    if *is_new {
                        self.sh.store.connections.push(c.clone());
                    } else if let Some(x) = self.sh.store.connections.iter_mut().find(|x| x.id == c.id) {
                        *x = c.clone();
                    }
                    self.sh.disconnect(&c.id);
                    self.sh.save();
                    self.nav_sel = Some(NavSel::Conn(c.id.clone()));
                    keep = false;
                }
                if !open {
                    keep = false;
                }
            }
            Dialog::Password { conn, pass, remember } => {
                let name = self.sh.conn_name(conn);
                let mut done: Option<bool> = None;
                win_sized(ctx, format!("Senha de {}", name), [440.0, 240.0]).show(ctx, |ui| {
                    let mut enter = false;
                    crate::icons::section_card_header(ui, &format!("Autenticação • {}", name), "Segredo local deste computador", |ui| {
                        ui.add(egui::Label::new("Esta conexão veio de um projeto e a senha não é guardada na pasta dele. Informe a senha para este computador.").wrap());
                        ui.add_space(6.0);
                        let r = ui.add(egui::TextEdit::singleline(pass).password(true).desired_width(f32::INFINITY));
                        if just_opened {
                            r.request_focus();
                        }
                        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            enter = true;
                        }
                        crate::icons::setting_row(ui, "Guardar neste computador", "Salva em secrets.json fora do repositório git.", true, |ui| {
                            crate::icons::toggle_switch(ui, remember);
                        });
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        if crate::icons::primary(ui, Icon::Plug, "Conectar").clicked() || enter {
                            done = Some(true);
                        }
                        if crate::icons::secondary_btn(ui, "Tentar sem senha").clicked() {
                            done = Some(false);
                        }
                    });
                });
                if let Some(connect) = done {
                    keep = false;
                    let id = conn.clone();
                    if connect {
                        let hidden = store::obfuscate(pass);
                        if *remember {
                            self.sh.store.set_secret(&id, &hidden);
                        } else if let Some(c) = self.sh.store.connections.iter_mut().find(|c| c.id == id) {
                            c.password = hidden;
                        }
                        self.sh.save();
                    } else {
                        self.sh.password_declined.insert(id.clone());
                    }
                    if let Err(e) = self.sh.connect(&id) {
                        self.toast(e);
                    }
                }
            }
            Dialog::ConfirmDisconnect { conn, reconnect, rows } => {
                let name = self.sh.conn_name(conn);
                let verb = if *reconnect { "reconectar" } else { "desconectar" };
                let mut choice: Option<Option<bool>> = None;
                win_sized(ctx, format!("Alterações pendentes em {}", name), [480.0, 210.0]).show(ctx, |ui| {
                    crate::icons::section_card(ui, "Transação aberta com alterações pendentes", |ui| {
                        ui.add(egui::Label::new(format!("Há {} registro(s) alterado(s) em uma transação aberta. O que fazer antes de {}?", rows, verb)).wrap());
                    });
                    crate::icons::modal_footer(ui, "Esc mantém a sessão aberta", |ui| {
                        if crate::icons::primary(ui, Icon::Check, "Commit e continuar").clicked() {
                            choice = Some(Some(true));
                        }
                        if crate::icons::secondary_btn(ui, "Rollback").clicked() {
                            choice = Some(Some(false));
                        }
                        if crate::icons::secondary_btn(ui, "Cancelar").clicked() {
                            choice = Some(None);
                        }
                    });
                });
                if let Some(c) = choice {
                    keep = false;
                    if let Some(commit) = c {
                        let (id, re) = (conn.clone(), *reconnect);
                        self.finish_disconnect(&id, re, Some(commit));
                    }
                }
            }
            Dialog::ConfirmDelete(id) => {
                let name = self.sh.conn_name(id);
                win_sized(ctx, "Excluir conexão", [420.0, 190.0]).show(ctx, |ui| {
                    crate::icons::section_card(ui, "Confirmar exclusão", |ui| {
                        ui.label(format!("Excluir a conexão “{}”?", name));
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        if crate::icons::primary(ui, Icon::Trash, "Excluir").clicked() {
                            self.sh.disconnect(id);
                            self.sh.store.connections.retain(|c| &c.id != id);
                            self.sh.save();
                            keep = false;
                        }
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
            }
            Dialog::Export { conn, sql, rows, opts, dir, file, to_clipboard, msg } => {
                let mut open = true;
                let export_shortcut = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter));
                let mut do_run = export_shortcut;
                let kind = self.sh.kind(conn);
                let prev_open_id = egui::Id::new("export_preview_open");
                let mut prev_open = ctx.data(|d| d.get_temp::<bool>(prev_open_id).unwrap_or(true));
                win_sized(ctx, "Exportar dados", [660.0, 620.0]).open(&mut open).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    // Source Context Badge Strip
                    egui::Frame::new()
                        .fill(pl.panel)
                        .stroke(egui::Stroke::new(1.0, pl.border))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(12, 7))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                crate::icons::chip(ui, Some(Icon::Table), if opts.table_name.is_empty() { "resultado" } else { &opts.table_name }, pl.accent);
                                if let Some(qr) = rows.as_ref() {
                                    crate::icons::chip(ui, None, &format!("{} linhas", qr.rows.len()), pl.warn);
                                }
                            });
                        });
                    ui.add_space(8.0);
                    egui::ScrollArea::both().auto_shrink([false, false]).max_height(ctx.content_rect().height() * 0.66).show(ui, |ui| {
                        crate::icons::section_card_header(ui, "Formato de saída", "Escolha o formato de serialização", |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for f in Format::ALL {
                                    if crate::icons::selectable_tile(ui, None, Some(Icon::Export), f.label(), opts.format == f, egui::vec2(130.0, 36.0)).clicked() {
                                        opts.format = f;
                                    }
                                }
                            });
                        });
                        ui.add_space(10.0);
                        crate::icons::section_card_header(ui, &format!("Opções • {}", opts.format.label()), "Regras de delimitador, aspas e formatação", |ui| {
                            match opts.format {
                                Format::Csv => {
                                    ui.columns(3, |cols| {
                                        cols[0].label(RichText::new("Delimitador").strong().color(pl.text));
                                        cols[0].add(egui::TextEdit::singleline(&mut opts.delimiter).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                        cols[1].label(RichText::new("Aspas").strong().color(pl.text));
                                        cols[1].add(egui::TextEdit::singleline(&mut opts.quote_char).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                        cols[2].label(RichText::new("Texto para NULL").strong().color(pl.text));
                                        cols[2].add(egui::TextEdit::singleline(&mut opts.null_string).font(egui::TextStyle::Monospace).hint_text("(vazio)").desired_width(f32::INFINITY));
                                    });
                                    crate::icons::setting_row(ui, "Incluir linha de cabeçalho", "Adiciona os nomes das colunas na primeira linha do CSV.", true, |ui| {
                                        crate::icons::toggle_switch(ui, &mut opts.header);
                                    });
                                    crate::icons::setting_row(ui, "Sempre usar aspas", "Envolve todos os valores entre aspas, mesmo sem delimitador interno.", true, |ui| {
                                        crate::icons::toggle_switch(ui, &mut opts.quote_always);
                                    });
                                    crate::icons::setting_row(ui, "Escapar fórmulas de planilha", "Protege células iniciadas por =, +, - ou @ contra injeção em Excel/Calc.", true, |ui| {
                                        crate::icons::toggle_switch(ui, &mut opts.escape_formulas);
                                    });
                                }
                                Format::Sql => {
                                    ui.columns(2, |cols| {
                                        cols[0].label(RichText::new("Linhas por INSERT").strong().color(pl.text));
                                        let mut n = opts.rows_in_statement as u32;
                                        cols[0].add(egui::DragValue::new(&mut n).range(1..=10000));
                                        opts.rows_in_statement = n as usize;
                                        cols[1].label(RichText::new("Nome da tabela").strong().color(pl.text));
                                        cols[1].add(egui::TextEdit::singleline(&mut opts.table_name).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                    });
                                    crate::icons::setting_row(ui, "Palavras-chave em maiúsculas", "Gera INSERT INTO e VALUES em caixa alta.", true, |ui| {
                                        crate::icons::toggle_switch(ui, &mut opts.keyword_upper);
                                    });
                                    crate::icons::setting_row(ui, "Omitir esquema", "Usa apenas o nome da tabela sem prefixo de schema.", true, |ui| {
                                        crate::icons::toggle_switch(ui, &mut opts.omit_schema);
                                    });
                                }
                                Format::Xml => {
                                    crate::icons::setting_row(ui, "Incluir declaração DOCTYPE", "Adiciona cabeçalho DOCTYPE ao documento XML.", false, |ui| {
                                        crate::icons::toggle_switch(ui, &mut opts.include_doctype);
                                    });
                                }
                                Format::Txt => {
                                    crate::icons::setting_row(ui, "Mostrar cabeçalho", "Exibe linha de títulos das colunas alinhadas.", false, |ui| {
                                        crate::icons::toggle_switch(ui, &mut opts.header);
                                    });
                                    crate::icons::setting_row(ui, "Mostrar texto NULL", "Imprime NULL explícito em vez de espaço em branco.", true, |ui| {
                                        crate::icons::toggle_switch(ui, &mut opts.show_nulls);
                                    });
                                }
                                Format::Markdown => {
                                    crate::icons::setting_row(ui, "Separador de cabeçalho Markdown", "Inclui a linha | --- | --- | abaixo dos títulos.", false, |ui| {
                                        crate::icons::toggle_switch(ui, &mut opts.md_header_sep);
                                    });
                                }
                                _ => {
                                    crate::icons::setting_row(ui, "Incluir cabeçalho", "Inclui metadados/nomes das colunas na saída.", false, |ui| {
                                        crate::icons::toggle_switch(ui, &mut opts.header);
                                    });
                                }
                            }
                        });
                        ui.add_space(10.0);
                        crate::icons::section_card(ui, "", |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Destino").size(14.5).strong().color(pl.text));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    crate::icons::seg_track(ui, |ui| {
                                        if crate::icons::seg_item(ui, "Salvar em arquivo", !*to_clipboard, None).clicked() {
                                            *to_clipboard = false;
                                        }
                                        if crate::icons::seg_item(ui, "Área de transferência", *to_clipboard, None).clicked() {
                                            *to_clipboard = true;
                                        }
                                    });
                                });
                            });
                            ui.add_space(6.0);
                            if !*to_clipboard {
                                ui.columns(2, |cols| {
                                    cols[0].label(RichText::new("Pasta").strong().color(pl.text));
                                    cols[0].add(egui::TextEdit::singleline(dir).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                    cols[1].label(RichText::new("Nome do arquivo").strong().color(pl.text));
                                    cols[1].horizontal(|ui| {
                                        ui.add(egui::TextEdit::singleline(file).font(egui::TextStyle::Monospace).desired_width((ui.available_width() - 48.0).max(80.0)));
                                        crate::icons::chip(ui, None, &format!(".{}", opts.format.ext()), pl.accent);
                                    });
                                });
                            } else {
                                ui.label(RichText::new("A saída formatada completa será copiada diretamente para a área de transferência do sistema.").small().color(pl.weak));
                            }
                        });
                        ui.add_space(10.0);
                        crate::icons::section_card(ui, "", |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Prévia ao vivo").size(14.0).strong().color(pl.text));
                                ui.label(RichText::new("(primeiras linhas)").small().color(pl.weak));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button(if prev_open { "Ocultar" } else { "Mostrar" }).clicked() {
                                        prev_open = !prev_open;
                                    }
                                });
                            });
                            if prev_open {
                                ui.add_space(6.0);
                                let preview = export_preview(rows.as_ref(), opts, kind);
                                egui::Frame::new()
                                    .fill(pl.surface_lowest)
                                    .stroke(egui::Stroke::new(1.0, pl.border))
                                    .inner_margin(10.0)
                                    .corner_radius(6.0)
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.add(egui::Label::new(RichText::new(preview).monospace().small().color(pl.text)).wrap());
                                    });
                            }
                        });
                    });
                    ctx.data_mut(|d| d.insert_temp(prev_open_id, prev_open));
                    status_label(ui, msg);
                    crate::icons::modal_footer(ui, "Ctrl+Enter exporta • Esc fecha", |ui| {
                        if crate::icons::primary(ui, Icon::Export, "Exportar (Ctrl+Enter)").clicked() {
                            do_run = true;
                        }
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if do_run {
                    *msg = Some(do_export(&self.sh, conn, sql, rows.as_ref(), opts, dir, file, *to_clipboard, ctx));
                }
                if !open {
                    keep = false;
                }
            }
            Dialog::Import { conn, schema, table, path, delim, header, create, msg } => {
                let mut open = true;
                win_sized(ctx, format!("Importar CSV em {}", table), [560.0, 360.0]).open(&mut open).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    egui::ScrollArea::both().auto_shrink([false, false]).max_height(ctx.content_rect().height() * 0.68).show(ui, |ui| {
                        crate::icons::section_card_header(ui, "Origem & Opções CSV", &format!("Destino: {}", table), |ui| {
                            ui.columns(2, |cols| {
                                cols[0].label(RichText::new("Arquivo CSV").strong().color(pl.text));
                                cols[0].add(egui::TextEdit::singleline(path).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                cols[1].label(RichText::new("Delimitador").strong().color(pl.text));
                                cols[1].add(egui::TextEdit::singleline(delim).font(egui::TextStyle::Monospace).desired_width(70.0));
                            });
                            crate::icons::setting_row(ui, "Primeira linha contém cabeçalho", "Usa os títulos da primeira linha como nomes das colunas.", true, |ui| {
                                crate::icons::toggle_switch(ui, header);
                            });
                            crate::icons::setting_row(ui, "Criar tabela se não existir", "Infere os tipos das colunas pelas primeiras 100 linhas.", true, |ui| {
                                crate::icons::toggle_switch(ui, create);
                            });
                        });
                    });
                    status_label(ui, msg);
                    crate::icons::modal_footer(ui, "Esc fecha a janela", |ui| {
                        if crate::icons::primary(ui, Icon::Plus, "Importar CSV").clicked() {
                            *msg = Some(do_import(&mut self.sh, conn, schema, table, path, delim, *header, *create));
                        }
                        if crate::icons::secondary_btn(ui, "Fechar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if !open {
                    keep = false;
                }
            }
            Dialog::Text { title, text } => {
                let mut open = true;
                let t = title.clone();
                win_sized(ctx, t, [580.0, 400.0]).open(&mut open).show(ctx, |ui| {
                    egui::ScrollArea::both().auto_shrink([false, false]).max_height(ctx.content_rect().height() * 0.68).show(ui, |ui| {
                        crate::icons::section_card(ui, "Conteúdo SQL", |ui| {
                            ui.add(egui::TextEdit::multiline(text).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                        });
                    });
                    crate::icons::modal_footer(ui, "Esc fecha", |ui| {
                        if crate::icons::primary(ui, Icon::Script, "Abrir no editor SQL").clicked() {
                            let c = self.current_conn();
                            self.sh.req(Req::OpenSql { conn: c, text: text.clone(), title: None });
                            keep = false;
                        }
                        if crate::icons::secondary_btn(ui, "Copiar").clicked() {
                            ui.ctx().copy_text(text.clone());
                        }
                    });
                });
                if !open {
                    keep = false;
                }
            }
            Dialog::Params { tab, names, vals, stmts, new_tab } => {
                let mut open = true;
                let submit_shortcut = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter));
                let mut submit = submit_shortcut;
                let mut cancel = false;
                win_sized(ctx, "Vincular parâmetros", [560.0, 290.0]).open(&mut open).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    egui::Frame::new()
                        .fill(pl.panel)
                        .stroke(egui::Stroke::new(1.0, pl.border))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                crate::icons::chip(ui, Some(Icon::Bolt), &format!("{} parâmetro(s)", names.len()), pl.warn);
                                ui.label(RichText::new("Tab avança selecionando tudo • digite para substituir").small().color(pl.weak));
                            });
                        });
                    ui.add_space(8.0);
                    egui::ScrollArea::both().auto_shrink([false, true]).max_height(ctx.content_rect().height() * 0.58).show(ui, |ui| {
                        crate::icons::section_card(ui, "", |ui| {
                            ui.columns(2, |cols| {
                                cols[0].label(RichText::new("PARÂMETRO").small().strong().color(pl.weak));
                                cols[1].label(RichText::new("VALOR").small().strong().color(pl.weak));
                            });
                            let r_sep = ui.available_rect_before_wrap();
                            ui.painter().line_segment([egui::pos2(r_sep.left(), r_sep.top()), egui::pos2(r_sep.right(), r_sep.top())], egui::Stroke::new(1.0, pl.border));
                            ui.add_space(6.0);
                            for (idx, (n, v)) in names.iter().zip(vals.iter_mut()).enumerate() {
                                let is_var = n.starts_with("${");
                                let disp = if is_var { n.clone() } else { format!(":{}", n) };
                                let kind_lbl = if is_var { "variável de texto" } else { "parâmetro literal" };
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(155.0);
                                        ui.label(RichText::new(disp).monospace().strong().color(pl.warn));
                                        ui.label(RichText::new(kind_lbl).small().color(pl.weak));
                                    });
                                    let r = ui.add(egui::TextEdit::singleline(v).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                    focus_and_select_all(ctx, &r, v, just_opened && idx == 0);
                                });
                                ui.add_space(4.0);
                            }
                        });
                    });
                    crate::icons::modal_footer(ui, "Ctrl+Enter executa • Esc cancela", |ui| {
                        if crate::icons::primary(ui, Icon::Play, "Executar consulta (Ctrl+Enter)").clicked() {
                            submit = true;
                        }
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            cancel = true;
                        }
                    });
                });
                if submit {
                    let pairs: Vec<(String, String)> = names.iter().cloned().zip(vals.iter().cloned()).collect();
                    for (k, v) in &pairs {
                        // remembered only to fill the dialog next time: they do not become @set variables
                        self.sh.param_vals.retain(|(n, _)| n != k);
                        self.sh.param_vals.push((k.clone(), v.clone()));
                    }
                    let (vars, params): (Pairs, Pairs) = pairs.into_iter().partition(|(k, _)| k.starts_with("${"));
                    // a variable is text put in the SQL as typed; a parameter becomes a literal
                    let vars: Vec<(String, String)> = vars.into_iter().map(|(k, v)| (k[2..k.len() - 1].to_string(), v)).collect();
                    let final_stmts: Vec<String> = stmts.iter().map(|s| crate::sqltext::substitute_params(&crate::sqltext::substitute_vars(s, &vars), &params)).collect();
                    let nt = *new_tab;
                    let tid = *tab;
                    if let Some(i) = self.tabs.iter().position(|t| t.id == tid) {
                        if let TabKind::Sql(s) = &mut self.tabs[i].kind {
                            if let Some(c) = s.conn.clone() {
                                s.start(&mut self.sh, &c, final_stmts, nt, tid);
                            }
                        }
                    }
                    keep = false;
                } else if cancel || !open {
                    if let Some(i) = self.tabs.iter().position(|t| t.id == *tab) {
                        if let TabKind::Sql(s) = &mut self.tabs[i].kind {
                            s.pending_params = None;
                        }
                    }
                    keep = false;
                }
            }
            Dialog::ConfirmRun { tab, stmts, new_tab, env } => {
                win_sized(ctx, "Confirmar execução", [520.0, 260.0]).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    crate::icons::section_card_header(ui, &format!("Proteção de ambiente • {}", env), "Alteração de dados detectada", |ui| {
                        ui.colored_label(pl.err, format!("Conexão de {}: esta instrução altera dados.", env));
                        ui.add_space(4.0);
                        for s in stmts.iter().take(5) {
                            ui.label(RichText::new(one_line(s)).monospace().color(pl.text));
                        }
                    });
                    crate::icons::modal_footer(ui, "Esc cancela a execução", |ui| {
                        if crate::icons::primary(ui, Icon::Play, "Executar").clicked() {
                            let (tid, nt, list) = (*tab, *new_tab, stmts.clone());
                            if let Some(i) = self.tabs.iter().position(|t| t.id == tid) {
                                if let TabKind::Sql(s) = &mut self.tabs[i].kind {
                                    if let Some(c) = s.conn.clone() {
                                        s.start_confirmed(&mut self.sh, &c, list, nt);
                                    }
                                }
                            }
                            keep = false;
                        }
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
            }
            Dialog::Git { msg, output, avail, repo, branch, changed, dir } => {
                let dir = dir.clone();
                let mut open = true;
                let mut action: Option<u8> = None;
                win_sized(ctx, "Versionamento dos scripts (git)", [620.0, 500.0]).open(&mut open).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    egui::ScrollArea::both().auto_shrink([false, false]).max_height(ctx.content_rect().height() * 0.7).show(ui, |ui| {
                        crate::icons::section_card_header(ui, "Repositório do projeto", "Status e ações locais (git)", |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(dir.display().to_string()).monospace().color(pl.text));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Abrir").clicked() {
                                        crate::shared::open_path(&dir);
                                    }
                                    if ui.small_button("Copiar").clicked() {
                                        ui.ctx().copy_text(dir.display().to_string());
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            if !*avail {
                                ui.colored_label(pl.err, "O programa git não foi encontrado neste computador. Instale o git para usar o versionamento.");
                            } else if *repo {
                                crate::icons::chip(ui, Some(Icon::Check), &format!("Repositório git • ramo {} • {} arquivo(s) alterado(s)", branch, changed), pl.ok);
                            } else {
                                crate::icons::chip(ui, Some(Icon::Lock), "Esta pasta ainda não é um repositório git", pl.warn);
                            }
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if *avail && !*repo && crate::icons::primary(ui, Icon::Plus, "Iniciar repositório").clicked() {
                                    action = Some(0);
                                }
                                if *repo {
                                    if crate::icons::button(ui, Icon::Refresh, "Status").clicked() {
                                        action = Some(1);
                                    }
                                    if crate::icons::button(ui, Icon::Script, "Histórico").clicked() {
                                        action = Some(2);
                                    }
                                }
                            });
                            if *avail {
                                let missing = crate::git::missing_ignores(&dir);
                                if !missing.is_empty() {
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(egui::RichText::new(format!("O .gitignore não exclui os arquivos locais ({}).", missing.join(", "))).small().weak());
                                        if ui.small_button("Criar .gitignore sugerido").clicked() {
                                            action = Some(4);
                                        }
                                    });
                                }
                            }
                        });
                        if *repo {
                            ui.add_space(10.0);
                            crate::icons::section_card_header(ui, "Registrar commit", "Salva alterações em disco neste repositório", |ui| {
                                ui.label(RichText::new("Mensagem do commit").strong().color(pl.text));
                                ui.add(egui::TextEdit::singleline(msg).desired_width(f32::INFINITY));
                                ui.add_space(6.0);
                                if crate::icons::primary(ui, Icon::Save, "Registrar todos os scripts (commit)").clicked() {
                                    action = Some(3);
                                }
                                ui.add_space(4.0);
                                ui.label(egui::RichText::new("Para enviar a um servidor (GitHub, GitLab...), use no terminal: git remote add origin <endereço> e git push.").small().weak());
                            });
                        }
                        if !output.is_empty() {
                            ui.add_space(10.0);
                            crate::icons::section_card(ui, "Saída do git", |ui| {
                                egui::Frame::new().fill(pl.surface_lowest).inner_margin(8.0).corner_radius(6.0).show(ui, |ui| {
                                    egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                                        ui.add(egui::TextEdit::multiline(&mut output.as_str()).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
                                    });
                                });
                            });
                        }
                    });
                    crate::icons::modal_footer(ui, "Esc fecha a janela", |ui| {
                        if crate::icons::secondary_btn(ui, "Fechar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if let Some(a) = action {
                    let out = match a {
                        0 => crate::git::init(&dir),
                        1 => crate::git::status(&dir),
                        2 => crate::git::log(&dir),
                        4 => crate::git::write_suggested_ignore(&dir),
                        _ => crate::git::commit_all(&dir, msg),
                    };
                    *output = out.text;
                    *repo = crate::git::is_repo(&dir);
                    *branch = crate::git::branch(&dir).unwrap_or_default();
                    *changed = crate::git::changed_files(&dir).len();
                    self.git_cache = None;
                }
                if !open {
                    keep = false;
                }
            }
            Dialog::RenameScript { path, name, msg } => {
                let mut open = true;
                let mut go = false;
                win_sized(ctx, "Renomear script", [440.0, 210.0]).open(&mut open).show(ctx, |ui| {
                    crate::icons::section_card(ui, "Novo nome do script", |ui| {
                        ui.horizontal(|ui| {
                            let r = ui.add(egui::TextEdit::singleline(name).font(egui::TextStyle::Monospace).desired_width(280.0));
                            if just_opened {
                                r.request_focus();
                            }
                            ui.label(".sql");
                        });
                        if let Some(m) = msg {
                            ui.colored_label(crate::icons::current_pal(ui).err, m.as_str());
                        }
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        go = crate::icons::primary(ui, Icon::Check, "Renomear").clicked();
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if go {
                    match self.rename_script(path, name) {
                        Ok(_) => keep = false,
                        Err(e) => *msg = Some(e),
                    }
                }
                if !open {
                    keep = false;
                }
            }
            Dialog::NewProject { name, dir, dir_edited, msg } => {
                let mut open = true;
                let mut go = false;
                win_sized(ctx, "Novo projeto", [500.0, 280.0]).open(&mut open).show(ctx, |ui| {
                    crate::icons::section_card_header(ui, "Criar projeto em pasta", "Conexões sem senha + scripts versionáveis", |ui| {
                        project_form(ui, name, dir, dir_edited, msg.as_deref(), "Um projeto é uma pasta com as conexões (sem senhas) e os scripts, pronta para versionar com git.", just_opened);
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        go = crate::icons::primary(ui, Icon::Folder, "Criar projeto").clicked();
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if go {
                    match self.sh.store.create_project(name, std::path::Path::new(dir.trim())) {
                        Ok(_) => {
                            self.sh.save();
                            self.toast("Projeto criado");
                            keep = false;
                        }
                        Err(e) => *msg = Some(e),
                    }
                }
                if !open {
                    keep = false;
                }
            }
            Dialog::OpenProject { dir, msg } => {
                let mut open = true;
                let mut go = false;
                win_sized(ctx, "Abrir projeto", [480.0, 240.0]).open(&mut open).show(ctx, |ui| {
                    crate::icons::section_card_header(ui, "Pasta do projeto", "Selecione a pasta que contém sqlion-project.json", |ui| {
                        ui.add(egui::Label::new("Pasta de um projeto existente ou clonado do git (a que contém sqlion-project.json).").wrap());
                        ui.add_space(6.0);
                        let r = ui.add(egui::TextEdit::singleline(dir).font(egui::TextStyle::Monospace).hint_text("/caminho/da/pasta").desired_width(f32::INFINITY));
                        if just_opened {
                            r.request_focus();
                        }
                        if let Some(m) = msg.as_ref() {
                            ui.colored_label(crate::icons::current_pal(ui).err, m.as_str());
                        }
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        go = crate::icons::primary(ui, Icon::Folder, "Abrir").clicked();
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if go {
                    let d = std::path::PathBuf::from(dir.trim());
                    if dir.trim().is_empty() {
                        *msg = Some("Informe a pasta do projeto".into());
                    } else if !d.join(store::PROJECT_FILE).is_file() {
                        *msg = Some(format!("A pasta não tem {}; use Novo projeto para criar um projeto nela", store::PROJECT_FILE));
                    } else {
                        match self.sh.store.open_project(&d) {
                            Ok(_) => {
                                self.sh.save();
                                self.toast("Projeto aberto");
                                keep = false;
                            }
                            Err(e) => *msg = Some(e),
                        }
                    }
                }
                if !open {
                    keep = false;
                }
            }
            Dialog::ConvertDefault { name, dir, dir_edited, msg } => {
                let mut open = true;
                let mut go = false;
                win_sized(ctx, "Converter o projeto padrão", [520.0, 290.0]).open(&mut open).show(ctx, |ui| {
                    crate::icons::section_card_header(ui, "Converter projeto padrão em pasta", "Copia conexões e scripts; senhas seguem locais", |ui| {
                        project_form(ui, name, dir, dir_edited, msg.as_deref(), "As conexões e os scripts do projeto padrão são copiados para a pasta; os arquivos originais só são removidos depois que tudo foi gravado. Senhas continuam apenas neste computador.", just_opened);
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        go = crate::icons::primary(ui, Icon::Folder, "Converter").clicked();
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if go {
                    self.save_loose_scripts();
                    let old_dir = self.scripts_dir.clone();
                    match self.sh.store.convert_default_project(name, std::path::Path::new(dir.trim()), &old_dir) {
                        Ok(p) => {
                            self.relink_tabs_after_convert(&old_dir, &p.scripts_dir());
                            self.sh.save();
                            self.toast(format!("Projeto padrão convertido em “{}”", p.name));
                            keep = false;
                        }
                        Err(e) => *msg = Some(e),
                    }
                }
                if !open {
                    keep = false;
                }
            }
            Dialog::Folder { project, old, name, msg } => {
                let mut open = true;
                let mut go = false;
                let title = if old.is_some() { "Renomear pasta" } else { "Nova pasta" };
                win_sized(ctx, title, [420.0, 200.0]).open(&mut open).show(ctx, |ui| {
                    crate::icons::section_card(ui, "Nome da pasta", |ui| {
                        let r = ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY));
                        if just_opened {
                            r.request_focus();
                        }
                        if let Some(m) = msg.as_ref() {
                            ui.colored_label(crate::icons::current_pal(ui).err, m.as_str());
                        }
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        go = crate::icons::primary(ui, Icon::Folder, if old.is_some() { "Renomear" } else { "Criar" }).clicked();
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if go {
                    let r = match old {
                        Some(o) => self.sh.store.rename_folder(project, o, name),
                        None => self.sh.store.add_folder(project, name),
                    };
                    match r {
                        Ok(_) => {
                            self.sh.save();
                            keep = false;
                        }
                        Err(e) => *msg = Some(e),
                    }
                }
                if !open {
                    keep = false;
                }
            }
            Dialog::ConfirmAutoCommit { conn, stmts, rows, dont_ask } => {
                let name = self.sh.conn_name(conn);
                let mut choice: Option<bool> = None;
                win_sized(ctx, format!("Mudar {} para Auto commit?", name), [500.0, 240.0]).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    crate::icons::section_card(ui, "Confirmação automática", |ui| {
                        ui.add(egui::Label::new("No modo Auto cada instrução é confirmada (commit) imediatamente e não pode ser desfeita com Rollback.").wrap());
                        if *stmts > 0 || *rows > 0 {
                            ui.add_space(6.0);
                            ui.colored_label(pl.warn, format!("Há {} instrução(ões) pendente(s) afetando {} registro(s): serão confirmadas agora, antes da troca.", stmts, rows));
                        } else {
                            crate::icons::setting_row(ui, "Não perguntar de novo", "Apenas quando não houver pendências.", true, |ui| {
                                crate::icons::toggle_switch(ui, dont_ask);
                            });
                        }
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        if crate::icons::primary(ui, Icon::Check, "Mudar para Auto").clicked() {
                            choice = Some(true);
                        }
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            choice = Some(false);
                        }
                    });
                });
                if let Some(ok) = choice {
                    keep = false;
                    if ok {
                        if *dont_ask && *stmts == 0 && *rows == 0 {
                            self.sh.store.prefs.confirm_auto_commit = false;
                            self.sh.save();
                        }
                        let c = conn.clone();
                        self.set_tx_mode_of(&c, crate::db::TxMode::Auto);
                    }
                }
            }
            Dialog::RenameProject { id, name, msg } => {
                let mut open = true;
                let mut go = false;
                win_sized(ctx, "Renomear projeto", [420.0, 200.0]).open(&mut open).show(ctx, |ui| {
                    crate::icons::section_card(ui, "Novo nome do projeto", |ui| {
                        let r = ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY));
                        if just_opened {
                            r.request_focus();
                        }
                        if let Some(m) = msg {
                            ui.colored_label(crate::icons::current_pal(ui).err, m.as_str());
                        }
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        go = crate::icons::primary(ui, Icon::Check, "Renomear").clicked();
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if go {
                    match self.sh.store.rename_project(id, name) {
                        Ok(_) => {
                            self.sh.save();
                            keep = false;
                        }
                        Err(e) => *msg = Some(e),
                    }
                }
                if !open {
                    keep = false;
                }
            }
            Dialog::DeleteProject { id, msg } => {
                let proj = self.sh.store.projects.iter().find(|p| &p.id == id).cloned();
                let (nc, ns) = self.sh.store.project_counts(id);
                let unsaved = self.tabs.iter().filter(|t| self.tab_in_project(t, id)).any(|t| match &t.kind {
                    TabKind::Sql(s) => s.dirty,
                    TabKind::Table(tt) => tt.grid.as_ref().map(|g| g.pending_changes() > 0).unwrap_or(false),
                    _ => false,
                });
                let pending = self.project_pending_rows(id);
                win_sized(ctx, "Excluir a pasta do projeto", [520.0, 270.0]).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    crate::icons::section_card(ui, "Ação irreversível", |ui| {
                        match &proj {
                            Some(p) => {
                                ui.add(egui::Label::new(format!("Apagar do disco a pasta “{}” e tudo o que há nela?", p.path)).wrap());
                                ui.label(format!("{} conexão(ões) e {} script(s) deixam de existir. Esta ação não pode ser desfeita.", nc, ns));
                            }
                            None => {
                                ui.label("Projeto não encontrado.");
                            }
                        }
                        if unsaved {
                            ui.add_space(4.0);
                            ui.colored_label(pl.warn, "Há abas deste projeto com alterações não gravadas; elas serão perdidas.");
                        }
                        if let Some(rows) = pending {
                            ui.add_space(4.0);
                            ui.add(egui::Label::new(egui::RichText::new(format!("Há {} registro(s) alterado(s) em transações abertas nas conexões deste projeto; elas serão desfeitas (rollback).", rows)).color(pl.warn)).wrap());
                        }
                        if let Some(m) = msg.as_ref() {
                            ui.colored_label(pl.err, m.as_str());
                        }
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        if proj.is_some() && crate::icons::primary(ui, Icon::Trash, "Excluir a pasta").clicked() {
                            *msg = Some(String::new());
                        }
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if msg.as_deref() == Some("") {
                    *msg = None;
                    let pid = id.clone();
                    match self.delete_project(&pid) {
                        Ok(_) => keep = false,
                        Err(e) => *msg = Some(e),
                    }
                }
            }
            Dialog::ExportBundle(st) => keep = self.export_bundle_dialog(ctx, st),
            Dialog::ImportBundle(st) => keep = self.import_bundle_dialog(ctx, st),
            Dialog::RemoveProject { id, rows } => {
                let name = self.sh.store.projects.iter().find(|p| &p.id == id).map(|p| p.name.clone()).unwrap_or_default();
                let mut confirm = false;
                win_sized(ctx, "Remover o projeto da lista", [500.0, 230.0]).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    crate::icons::section_card(ui, "Remover da lista", |ui| {
                        ui.add(egui::Label::new(format!("Remover “{}” da lista? A pasta continua no disco e pode ser aberta de novo.", name)).wrap());
                        ui.add_space(4.0);
                        ui.add(egui::Label::new(egui::RichText::new(format!("Há {} registro(s) alterado(s) em transações abertas nas conexões deste projeto; elas serão desfeitas (rollback).", rows)).color(pl.warn)).wrap());
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        if crate::icons::primary(ui, Icon::Cross, "Remover da lista").clicked() {
                            confirm = true;
                        }
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
                if confirm {
                    let pid = id.clone();
                    self.remove_project(&pid);
                    keep = false;
                }
            }
            Dialog::DeleteScript(path) => {
                let fname = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                win_sized(ctx, "Excluir script", [460.0, 200.0]).show(ctx, |ui| {
                    crate::icons::section_card(ui, "Confirmar exclusão", |ui| {
                        ui.add(egui::Label::new(format!("Excluir o arquivo “{}”? Se a pasta usa git, o histórico ainda guarda as versões anteriores.", fname)).wrap());
                    });
                    crate::icons::modal_footer(ui, "Esc para cancelar", |ui| {
                        if crate::icons::primary(ui, Icon::Trash, "Excluir").clicked() {
                            self.delete_script(path);
                            keep = false;
                        }
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            keep = false;
                        }
                    });
                });
            }
            Dialog::Prefs => {
                let mut open = true;
                let mut close_clicked = false;
                let before = serde_json::to_string(&self.sh.store.prefs).unwrap_or_default();
                let mut tab = self.prefs_tab;
                let mut search = self.prefs_search.clone();
                if just_opened {
                    ctx.data_mut(|d| {
                        d.remove::<bool>(egui::Id::new("prefs_timeout_changed"));
                        d.remove::<Option<crate::store::ShortcutAction>>(egui::Id::new("sc_capturing"));
                        d.remove::<Option<(crate::store::ShortcutAction, crate::store::KeyBind, crate::store::ShortcutAction)>>(egui::Id::new("sc_conflict"));
                    });
                }
                win_sized(ctx, "Preferências", [820.0, 600.0]).open(&mut open).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    // Stitch Header: Auto-saved chip + Global Search Bar
                    ui.horizontal(|ui| {
                        crate::icons::chip(ui, Some(Icon::Save), "Salvas automaticamente", pl.ok);
                        ui.label(egui::RichText::new(format!("em {}", store::config_dir().join("workspace.json").display())).small().color(pl.weak));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !search.is_empty() && ui.small_button("×").on_hover_text("Limpar busca").clicked() {
                                search.clear();
                            }
                            ui.add(
                                egui::TextEdit::singleline(&mut search)
                                    .id(egui::Id::new("prefs_search_input"))
                                    .hint_text("🔎 Buscar configuração…")
                                    .desired_width(240.0),
                            );
                        });
                    });
                    ui.add_space(6.0);
                    // Stitch 5 Clean Underlined Top Tabs (single row)
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for t in crate::app::PrefsTab::ALL {
                            if crate::icons::underline_tab(ui, prefs_tab_icon(t), t.label(), tab == t && search.trim().is_empty()).clicked() {
                                tab = t;
                                search.clear();
                            }
                        }
                    });
                    let r_sep = ui.available_rect_before_wrap();
                    ui.painter().line_segment([egui::pos2(r_sep.left(), r_sep.top()), egui::pos2(r_sep.right(), r_sep.top())], egui::Stroke::new(1.0, pl.border));
                    ui.add_space(10.0);
                    let p = &mut self.sh.store.prefs;
                    egui::ScrollArea::both().auto_shrink([false, false]).max_height(ctx.content_rect().height() * 0.68).show(ui, |ui| {
                        if !search.trim().is_empty() {
                            prefs_search_results(ui, p, search.trim());
                        } else {
                            match tab {
                                crate::app::PrefsTab::General => prefs_tab_general(ui, p),
                                crate::app::PrefsTab::SqlEditor => prefs_tab_editor(ui, p),
                                crate::app::PrefsTab::ExecutionGrid => prefs_tab_exec_grid(ui, p),
                                crate::app::PrefsTab::Connections => prefs_tab_connections(ui, p),
                                crate::app::PrefsTab::Shortcuts => prefs_tab_shortcuts(ui, p),
                            }
                        }
                    });
                    crate::icons::modal_footer(ui, "Esc fecha a janela • alterações gravadas na hora", |ui| {
                        if crate::icons::secondary_btn(ui, "Fechar (Esc)").clicked() {
                            close_clicked = true;
                        }
                    });
                });
                self.prefs_tab = tab;
                self.prefs_search = search;
                if serde_json::to_string(&self.sh.store.prefs).unwrap_or_default() != before {
                    self.sh.save();
                }
                if !open || close_clicked {
                    ctx.data_mut(|d| {
                        d.remove::<Option<crate::store::ShortcutAction>>(egui::Id::new("sc_capturing"));
                        d.remove::<Option<(crate::store::ShortcutAction, crate::store::KeyBind, crate::store::ShortcutAction)>>(egui::Id::new("sc_conflict"));
                    });
                    self.sh.save();
                    keep = false;
                }
            }
            Dialog::History { filter } => {
                let mut open = true;
                let mut close_clicked = false;
                win_sized(ctx, "Histórico de consultas", [780.0, 460.0]).open(&mut open).show(ctx, |ui| {
                    let pl = crate::icons::current_pal(ui);
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(filter).hint_text("🔎 Filtrar consultas…").desired_width(320.0));
                        crate::icons::chip(ui, None, &format!("{} registradas", self.sh.store.history.len()), pl.accent);
                    });
                    ui.add_space(6.0);
                    let f = filter.to_lowercase();
                    let page = self.sh.store.prefs.history_page;
                    let items: Vec<crate::store::HistoryEntry> = self.sh.store.history.iter().rev().filter(|h| f.is_empty() || h.sql.to_lowercase().contains(&f)).take(page).cloned().collect();
                    let mut load: Option<String> = None;
                    crate::icons::section_card(ui, "", |ui| {
                        egui::ScrollArea::both().auto_shrink([false, false]).max_height(ctx.content_rect().height() * 0.56).show(ui, |ui| {
                            egui::Grid::new("hist_grid").striped(true).num_columns(5).spacing([14.0, 6.0]).show(ui, |ui| {
                                for h in ["Hora", "Conexão", "Tempo", "Resultado", "SQL"] {
                                    ui.strong(h);
                                }
                                ui.end_row();
                                for h in &items {
                                    let t = chrono::DateTime::from_timestamp(h.when, 0).map(|d| d.with_timezone(&chrono::Local).format("%d/%m %H:%M:%S").to_string()).unwrap_or_default();
                                    ui.label(t);
                                    ui.label(&h.conn);
                                    ui.label(RichText::new(format!("{} ms", h.ms)).monospace());
                                    ui.label(if h.ok { RichText::new(&h.rows).color(pl.ok) } else { RichText::new("erro").color(pl.err) });
                                    if ui.link(one_line(&h.sql)).on_hover_text("Clique para abrir no editor").clicked() {
                                        load = Some(h.sql.clone());
                                    }
                                    ui.end_row();
                                }
                            });
                        });
                    });
                    if let Some(s) = load {
                        let c = self.current_conn();
                        self.sh.req(Req::OpenSql { conn: c, text: s, title: None });
                    }
                    crate::icons::modal_footer(ui, "Clique em qualquer SQL para abrir no editor • Esc fecha", |ui| {
                        if crate::icons::secondary_btn(ui, "Fechar (Esc)").clicked() {
                            close_clicked = true;
                        }
                    });
                });
                if !open || close_clicked {
                    keep = false;
                }
            }
            Dialog::About => {
                let mut open = true;
                win_sized(ctx, "Sobre", [500.0, 480.0]).open(&mut open).show(ctx, |ui| {
                    egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
                        let weak = crate::icons::current_pal(ui).weak;
                        crate::icons::section_card(ui, "Sqlion", |ui| {
                            ui.label(RichText::new(format!("Versão {}", env!("CARGO_PKG_VERSION"))).color(weak));
                            ui.add_space(4.0);
                            ui.add(egui::Label::new("Cliente de bancos de dados em Rust (egui): navegador de bancos, editor SQL, grade de dados editável, exportação e importação, diagrama ER, modos de transação (Auto, Manual, Smart) e projetos.").wrap());
                        });
                        ui.add_space(8.0);
                        crate::icons::section_card(ui, "Bancos & Licença", |ui| {
                            ui.label(RichText::new("Bancos suportados").strong());
                            ui.add(egui::Label::new("SQLite, PostgreSQL, MySQL/MariaDB, SQL Server e MongoDB.").wrap());
                            ui.add_space(6.0);
                            ui.label(RichText::new("Licença").strong());
                            ui.add(egui::Label::new(format!("{} — software livre. O código-fonte e o texto da licença acompanham o projeto (arquivo LICENSE).", env!("CARGO_PKG_LICENSE"))).wrap());
                        });
                        ui.add_space(8.0);
                        crate::icons::section_card(ui, "Créditos", |ui| {
                            ui.add(egui::Label::new("Inspirado no comportamento do DBeaver Community (Apache-2.0, © DBeaver Corp). Sqlion não é afiliado ao DBeaver nem endossado por seus autores; \"DBeaver\" é marca registrada de seus titulares.").wrap());
                            ui.add_space(4.0);
                            ui.add(egui::Label::new(RichText::new("Construído com egui/eframe, rusqlite, postgres, mysql, tiberius e mongodb.").small().color(weak)).wrap());
                        });
                    });
                });
                if !open {
                    keep = false;
                }
            }
            Dialog::ConfirmExit => {
                let mut open = true;
                let mut exit_now = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                let mut cancel = false;
                win_sized(ctx, "Sair do Sqlion", [420.0, 200.0]).open(&mut open).show(ctx, |ui| {
                    crate::icons::section_card(ui, "", |ui| {
                        ui.label("Deseja realmente sair do Sqlion?");
                        ui.add_space(4.0);
                        ui.label(RichText::new("As abas e preferências salvas permanecem preservadas.").small().color(crate::icons::current_pal(ui).weak));
                    });
                    crate::icons::modal_footer(ui, "Enter confirma • Esc cancela", |ui| {
                        if crate::icons::primary(ui, Icon::Cross, "Sair (Enter)").clicked() {
                            exit_now = true;
                        }
                        if crate::icons::secondary_btn(ui, "Cancelar (Esc)").clicked() {
                            cancel = true;
                        }
                    });
                });
                if exit_now {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    keep = false;
                } else if cancel || !open {
                    keep = false;
                }
            }
        }
        if esc_pressed && keep {
            if let Dialog::Params { tab, .. } = &d {
                if let Some(i) = self.tabs.iter().position(|t| t.id == *tab) {
                    if let TabKind::Sql(s) = &mut self.tabs[i].kind {
                        s.pending_params = None;
                    }
                }
            }
            keep = false;
        }
        if keep {
            self.dialog = Some(d);
        } else {
            self.last_dialog_disc = None;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn export_preview(rows: Option<&QueryResult>, opts: &ExportOptions, kind: Kind) -> String {
    let sample = match rows {
        Some(qr) => QueryResult {
            columns: qr.columns.clone(),
            rows: qr.rows.iter().take(4).cloned().collect(),
            ..Default::default()
        },
        None => QueryResult {
            columns: vec!["id".into(), "nome".into(), "observacao".into()],
            rows: vec![
                vec![Some("1".into()), Some("Exemplo".into()), None],
                vec![Some("2".into()), Some("Sqlion".into()), Some("OK".into())],
            ],
            ..Default::default()
        },
    };
    let rendered = export::render(&sample, opts, kind);
    rendered.lines().take(6).collect::<Vec<_>>().join("\n")
}

#[allow(clippy::too_many_arguments)]
fn do_export(sh: &Shared, conn: &str, sql: &str, rows: Option<&QueryResult>, opts: &ExportOptions, dir: &str, file: &str, clip: bool, ctx: &egui::Context) -> Result<String, String> {
    let qr = match rows {
        Some(r) => r.clone(),
        None => {
            let s = sh.session(conn).ok_or("Conexão fechada")?;
            let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
            g.run(sql, 0, 0).map_err(|e| e.to_string())?
        }
    };
    let text = export::render(&qr, opts, sh.kind(conn));
    if clip {
        ctx.copy_text(text);
        return Ok(format!("{} linhas copiadas para a área de transferência", qr.rows.len()));
    }
    let path = std::path::Path::new(dir).join(format!("{}.{}", file, opts.format.ext()));
    std::fs::write(&path, text).map_err(|e| format!("Não foi possível gravar: {}", e))?;
    Ok(format!("{} linhas exportadas para {}", qr.rows.len(), path.display()))
}

#[allow(clippy::too_many_arguments)]
fn do_import(sh: &mut Shared, conn: &str, schema: &str, table: &str, path: &str, delim: &str, header: bool, create: bool) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("Não foi possível ler o arquivo: {}", e))?;
    let o = CsvOptions { delimiter: delim.chars().next().unwrap_or(','), quote: '"' };
    let mut rows = export::parse_csv(&text, &o);
    if rows.is_empty() {
        return Err("Arquivo vazio".into());
    }
    let hdr: Vec<String> = if header { rows.remove(0) } else { (1..=rows[0].len()).map(|i| format!("column{}", i)).collect() };
    let kind = sh.kind(conn);
    let sess = sh.session(conn).ok_or("Conexão fechada")?;
    let q = sh.qualified(conn, schema, table);
    if kind == Kind::Mongo {
        let mut g = sess.lock().unwrap_or_else(|e| e.into_inner());
        let mut n = 0usize;
        for chunk in rows.chunks(100) {
            let docs: Vec<String> = chunk
                .iter()
                .map(|r| {
                    let fields: Vec<String> = (0..hdr.len())
                        .filter_map(|i| match r.get(i) {
                            Some(v) if !v.is_empty() => Some(format!("{}: {}", serde_json::to_string(&hdr[i]).unwrap_or_default(), crate::drivers::mongo_value(&Some(v.clone()), false))),
                            _ => None,
                        })
                        .collect();
                    format!("{{{}}}", fields.join(", "))
                })
                .collect();
            g.run(&format!("{}.insertMany([{}])", q, docs.join(", ")), 0, 0).map_err(|e| e.to_string())?;
            n += chunk.len();
        }
        drop(g);
        sh.tables.remove(&(conn.to_string(), schema.to_string()));
        return Ok(format!("{} documentos importados em {}", n, table));
    }
    let exists = sh.ensure_tables(conn, schema).iter().any(|(n, _)| n == table);
    let mut g = sess.lock().unwrap_or_else(|e| e.into_inner());
    if !exists {
        if !create {
            return Err("A tabela não existe".into());
        }
        let defs: Vec<String> = hdr
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let samples: Vec<&str> = rows.iter().take(crate::constants::IMPORT_TYPE_SAMPLES).map(|r| r.get(i).map(|s| s.as_str()).unwrap_or("")).collect();
                format!("{} {}", kind.quote(h), export::guess_type(&samples))
            })
            .collect();
        g.run(&format!("CREATE TABLE {} ({})", q, defs.join(", ")), 0, 0).map_err(|e| e.to_string())?;
    }
    let cols = hdr.iter().map(|h| kind.quote(h)).collect::<Vec<_>>().join(", ");
    let wrap = g.auto_commit();
    if wrap {
        g.run("BEGIN", 0, 0).map_err(|e| e.to_string())?;
    }
    let mut n = 0usize;
    let mut err = None;
    for chunk in rows.chunks(100) {
        let vals: Vec<String> = chunk
            .iter()
            .map(|r| {
                format!(
                    "({})",
                    (0..hdr.len())
                        .map(|i| match r.get(i) {
                            Some(v) if !v.is_empty() => export::sql_value(&Some(v.clone())),
                            _ => "NULL".into(),
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
            .collect();
        if let Err(e) = g.run(&format!("INSERT INTO {} ({}) VALUES {}", q, cols, vals.join(", ")), 0, 0) {
            err = Some(e.to_string());
            break;
        }
        n += chunk.len();
    }
    if wrap {
        let _ = g.run(if err.is_some() { "ROLLBACK" } else { "COMMIT" }, 0, 0);
    }
    drop(g);
    sh.tables.remove(&(conn.to_string(), schema.to_string()));
    sh.tmeta.remove(&(conn.to_string(), schema.to_string(), table.to_string()));
    match err {
        Some(e) => Err(e),
        None => Ok(format!("{} linhas importadas em {}", n, table)),
    }
}

/// Every dialog is built here: opens centered without a central pivot lock so all edges resize freely.
pub(crate) fn win_sized<'a>(ctx: &egui::Context, title: impl Into<egui::WidgetText>, size: [f32; 2]) -> egui::Window<'a> {
    let screen = ctx.content_rect();
    let pos = egui::pos2(
        (screen.center().x - size[0] * 0.5).max(screen.left() + 8.0),
        (screen.center().y - size[1] * 0.5).max(screen.top() + 8.0),
    );
    egui::Window::new(title).default_pos(pos).default_size(size).min_size([260.0, 140.0]).resizable(true).collapsible(false).constrain(true)
}

fn focus_and_select_all(ctx: &egui::Context, resp: &egui::Response, text: &str, request_initial_focus: bool) {
    if request_initial_focus {
        resp.request_focus();
    }
    if resp.gained_focus() {
        if let Some(mut state) = egui::TextEdit::load_state(ctx, resp.id) {
            let len = text.chars().count();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(len))));
            state.store(ctx, resp.id);
        }
    }
}

const PALETTE: [[u8; 3]; 12] = [
    [60, 140, 200],
    [51, 103, 145],
    [0, 117, 143],
    [66, 150, 80],
    [120, 170, 60],
    [230, 180, 40],
    [235, 130, 40],
    [190, 60, 60],
    [200, 70, 140],
    [130, 90, 190],
    [90, 100, 120],
    [30, 34, 42],
];

/// Sample shown in "Cores do editor": one piece of every category.
const COLOR_SAMPLE: &str = "-- clientes ativos\nselect c.nome, \"Cidade\", \"Apelido\", convert(varchar(10), getdate(), 103)\nfrom clientes c\nwhere c.id = @id and c.arquivo like 'rel_${data}.csv' and c.limite > 100";

/// "Editor" assists and "Cores do editor" (per theme) sections of the Preferences window.
fn prefs_tab_icon(tab: crate::app::PrefsTab) -> Icon {
    match tab {
        crate::app::PrefsTab::General => Icon::Settings,
        crate::app::PrefsTab::SqlEditor => Icon::Script,
        crate::app::PrefsTab::ExecutionGrid => Icon::Grid,
        crate::app::PrefsTab::Connections => Icon::Plug,
        crate::app::PrefsTab::Shortcuts => Icon::Bolt,
    }
}

#[derive(Clone, Copy)]
struct PrefItem {
    id: &'static str,
    tab: crate::app::PrefsTab,
    label: &'static str,
    keywords: &'static str,
}

const PREF_ITEMS: &[PrefItem] = &[
    PrefItem { id: "dark", tab: crate::app::PrefsTab::General, label: "Tema escuro", keywords: "tema claro escuro dark light" },
    PrefItem { id: "ui_style", tab: crate::app::PrefsTab::General, label: "Estilo visual (Modern Clean / Glass Aero)", keywords: "modern clean glass frutiger aero estilo visual" },
    PrefItem { id: "font_size", tab: crate::app::PrefsTab::General, label: "Tamanho da fonte da Interface", keywords: "fonte tamanho tipografia zoom interface" },
    PrefItem { id: "editor_font_size", tab: crate::app::PrefsTab::General, label: "Tamanho da fonte do Editor SQL", keywords: "fonte tamanho tipografia editor sql" },
    PrefItem { id: "grid_font_size", tab: crate::app::PrefsTab::General, label: "Tamanho da fonte do Grid de Resultados", keywords: "fonte tamanho tipografia grid resultados tabela" },
    PrefItem { id: "confirm_exit", tab: crate::app::PrefsTab::General, label: "Confirmar ao sair", keywords: "confirmar sair fechar janela encerrar" },
    PrefItem { id: "restore_tabs", tab: crate::app::PrefsTab::General, label: "Reabrir as abas da última sessão", keywords: "sessao abas restaurar reabrir" },
    PrefItem { id: "history_days", tab: crate::app::PrefsTab::General, label: "Dias de histórico", keywords: "historico dias retencao" },
    PrefItem { id: "history_page", tab: crate::app::PrefsTab::General, label: "Itens por página no histórico", keywords: "itens pagina historico paginacao" },
    PrefItem { id: "scripts_dir", tab: crate::app::PrefsTab::General, label: "Pasta dos scripts", keywords: "pasta scripts git diretorio" },
    PrefItem { id: "ac_auto_popup", tab: crate::app::PrefsTab::SqlEditor, label: "Abrir sugestões automaticamente ao digitar", keywords: "autocomplete sugestoes editor" },
    PrefItem { id: "ac_insert_single", tab: crate::app::PrefsTab::SqlEditor, label: "Inserir sozinha a única sugestão", keywords: "autocomplete unica sugestao" },
    PrefItem { id: "auto_close_pairs", tab: crate::app::PrefsTab::SqlEditor, label: "Fechar aspas e parênteses automaticamente", keywords: "parenteses aspas fechar pares" },
    PrefItem { id: "hl_metadata", tab: crate::app::PrefsTab::SqlEditor, label: "Colorir tabelas e colunas pelos metadados", keywords: "highlight metadados tabelas colunas" },
    PrefItem { id: "params_enabled", tab: crate::app::PrefsTab::SqlEditor, label: "Parâmetros :nome ligados", keywords: "parametros :nome bind" },
    PrefItem { id: "vars_enabled", tab: crate::app::PrefsTab::SqlEditor, label: "Variáveis ${nome} ligadas", keywords: "variaveis ${nome} @set" },
    PrefItem { id: "keyword_upper", tab: crate::app::PrefsTab::SqlEditor, label: "Maiúsculas nas palavras-chave ao formatar", keywords: "formatar maiusculas keywords sql" },
    PrefItem { id: "statement_delimiter", tab: crate::app::PrefsTab::SqlEditor, label: "Delimitador de instrução", keywords: "delimitador ponto e virgula ;" },
    PrefItem { id: "sql_colors", tab: crate::app::PrefsTab::SqlEditor, label: "Cores de sintaxe do editor", keywords: "cores sintaxe paleta tema" },
    PrefItem { id: "query_timeout_secs", tab: crate::app::PrefsTab::ExecutionGrid, label: "Tempo limite das consultas (s)", keywords: "timeout tempo limite consulta execucao" },
    PrefItem { id: "max_rows", tab: crate::app::PrefsTab::ExecutionGrid, label: "Linhas por página de resultado", keywords: "linhas pagina resultado grid max_rows" },
    PrefItem { id: "null_text", tab: crate::app::PrefsTab::ExecutionGrid, label: "Texto para NULL", keywords: "null texto nulo grid" },
    PrefItem { id: "default_auto_commit", tab: crate::app::PrefsTab::Connections, label: "Auto-commit em novas conexões", keywords: "auto-commit commit transacao conexao" },
    PrefItem { id: "confirm_auto_commit", tab: crate::app::PrefsTab::Connections, label: "Confirmar ao mudar para Auto commit", keywords: "confirmar auto-commit rollback transacao" },
];

const SHORTCUTS_LIST: &[(&str, &str)] = &[
    ("Ctrl+Enter", "Executar instrução atual / confirmar diálogo"),
    ("Alt+X", "Executar script"),
    ("Ctrl+\\", "Executar em nova aba de resultado"),
    ("Ctrl+Shift+E", "Plano de execução"),
    ("Ctrl+Shift+F", "Formatar SQL"),
    ("Ctrl+/", "Comentar / descomentar"),
    ("Ctrl+Espaço", "Autocompletar"),
    ("Ctrl+]", "Novo script SQL"),
    ("Ctrl+S", "Salvar script"),
    ("Ctrl+W", "Fechar aba"),
    ("F5", "Atualizar navegador"),
    ("F2 / duplo clique", "Editar célula"),
    ("Esc", "Fechar modal / popup"),
];

fn filter_pref_items(query: &str) -> Vec<&'static PrefItem> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    PREF_ITEMS.iter().filter(|item| item.label.to_lowercase().contains(&q) || item.keywords.to_lowercase().contains(&q) || item.tab.label().to_lowercase().contains(&q)).collect()
}

fn render_pref_item(ui: &mut egui::Ui, p: &mut crate::store::Prefs, id: &str, divider: bool) {
    match id {
        "dark" => {
            crate::icons::setting_row(ui, "Polaridade de cor", "Alterna entre o modo Escuro (padrão) e Claro.", divider, |ui| {
                crate::icons::seg_track(ui, |ui| {
                    if crate::icons::seg_item(ui, "Escuro", p.dark, None).clicked() {
                        p.dark = true;
                    }
                    if crate::icons::seg_item(ui, "Claro", !p.dark, None).clicked() {
                        p.dark = false;
                    }
                });
            });
        }
        "ui_style" => {
            if divider {
                ui.add_space(6.0);
            }
            let w = ((ui.available_width() - 12.0) * 0.5).max(180.0);
            ui.horizontal_wrapped(|ui| {
                if crate::icons::preset_card(
                    ui,
                    "Modern Clean (Padrão)",
                    "Superfícies tonais nítidas, profundidade sutil e alto contraste para longas sessões.",
                    p.ui_style == crate::store::UiStyle::Modern,
                    false,
                    w,
                )
                .clicked()
                {
                    p.ui_style = crate::store::UiStyle::Modern;
                }
                if crate::icons::preset_card(
                    ui,
                    "Glass / Frutiger Aero",
                    "Painéis translúcidos, gradientes vítreos nos botões e brilho especular nas bordas.",
                    p.ui_style == crate::store::UiStyle::Aero,
                    true,
                    w,
                )
                .clicked()
                {
                    p.ui_style = crate::store::UiStyle::Aero;
                }
            });
        }
        "font_size" => {
            crate::icons::setting_row(ui, "Interface", "Tamanho base de menus, navegador, diálogos e barra de ferramentas.", divider, |ui| {
                ui.add(egui::Slider::new(&mut p.font_size, 10.0..=22.0).suffix(" px"));
            });
        }
        "editor_font_size" => {
            crate::icons::setting_row(ui, "Editor SQL", "Tamanho da fonte monoespaçada do editor (acompanha a interface se não ajustado).", divider, |ui| {
                let mut sz = p.effective_editor_font_size();
                if ui.add(egui::Slider::new(&mut sz, 10.0..=22.0).suffix(" px")).changed() {
                    p.editor_font_size = Some(sz);
                }
            });
        }
        "grid_font_size" => {
            crate::icons::setting_row(ui, "Grid de Resultados", "Tamanho da fonte de cabeçalhos, células e painel de valor.", divider, |ui| {
                let mut sz = p.effective_grid_font_size();
                if ui.add(egui::Slider::new(&mut sz, 10.0..=22.0).suffix(" px")).changed() {
                    p.grid_font_size = Some(sz);
                }
            });
        }
        "confirm_exit" => {
            crate::icons::setting_row(ui, "Confirmar ao sair", "Exibe diálogo de confirmação antes de fechar a janela ou sair do aplicativo.", divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.confirm_exit);
            });
        }
        "restore_tabs" => {
            crate::icons::setting_row(ui, "Reabrir as abas da última sessão", "Mantém abas abertas e scripts ainda não gravados ao reabrir o aplicativo.", divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.restore_tabs);
            });
        }
        "history_days" => {
            crate::icons::setting_row(ui, "Retenção do histórico", "Quantidade de dias que o histórico de consultas permanece salvo.", divider, |ui| {
                let mut dd = p.history_days;
                ui.add(egui::DragValue::new(&mut dd).range(1..=3650).suffix(" dias"));
                p.history_days = dd;
            });
        }
        "history_page" => {
            crate::icons::setting_row(ui, "Itens por página no histórico", "Quantidade máxima de consultas exibidas por vez ao abrir o Histórico.", divider, |ui| {
                let mut hp = p.history_page;
                ui.add(egui::DragValue::new(&mut hp).range(10..=2000).suffix(" itens"));
                p.history_page = hp;
            });
        }
        "scripts_dir" => {
            crate::icons::setting_row(ui, "Pasta padrão de scripts", "Diretório base para scripts soltos e projeto padrão.", divider, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.scripts_dir).font(egui::TextStyle::Monospace).hint_text("~/.config/sqlion/scripts").desired_width(240.0));
                    if ui.small_button("Padrão").clicked() {
                        p.scripts_dir.clear();
                    }
                });
            });
        }
        "ac_auto_popup" => {
            crate::icons::setting_row(ui, "Sugestões automáticas ao digitar", "Desligado, a lista de autocomplete só abre com Ctrl+Espaço.", divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.ac_auto_popup);
            });
        }
        "ac_insert_single" => {
            crate::icons::setting_row(ui, "Inserir sugestão única automaticamente", "Completa na hora quando houver apenas uma correspondência.", divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.ac_insert_single);
            });
        }
        "auto_close_pairs" => {
            crate::icons::setting_row(ui, "Fechar aspas e parênteses automaticamente", "Insere o caractere de fechamento mantendo o cursor no meio.", divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.auto_close_pairs);
            });
        }
        "hl_metadata" => {
            crate::icons::setting_row(ui, "Colorir tabelas e colunas pelos metadados", "Destaca nomes de objetos conhecidos da conexão ativa.", divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.hl_metadata);
            });
        }
        "params_enabled" => {
            crate::icons::setting_row(ui, "Parâmetros :nome ligados", "Solicita valores de parâmetros nomeados antes de executar.", divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.params_enabled);
            });
        }
        "vars_enabled" => {
            crate::icons::setting_row(ui, "Variáveis ${nome} ligadas", "Substitui variáveis @set e placeholders de texto na consulta.", divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.vars_enabled);
            });
        }
        "keyword_upper" => {
            crate::icons::setting_row(ui, "Maiúsculas nas palavras-chave ao formatar", "Converte SELECT, FROM, WHERE e JOIN para caixa alta no Formatador SQL.", divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.keyword_upper);
            });
        }
        "statement_delimiter" => {
            crate::icons::setting_row(ui, "Delimitador de instrução", "Separador usado ao dividir scripts em múltiplas instruções.", divider, |ui| {
                ui.add(egui::TextEdit::singleline(&mut p.statement_delimiter).font(egui::TextStyle::Monospace).desired_width(60.0));
            });
        }
        "sql_colors" => {
            sql_colors_ui(ui, p);
        }
        "query_timeout_secs" => {
            crate::icons::setting_row(ui, "Tempo limite das consultas", "Cancela execuções acima deste tempo (0 = sem limite).", divider, |ui| {
                let mut qt = p.query_timeout_secs;
                if ui.add(egui::DragValue::new(&mut qt).range(0..=86_400).suffix(" s")).changed() {
                    p.query_timeout_secs = qt;
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("prefs_timeout_changed"), true));
                }
            });
            if ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new("prefs_timeout_changed")).unwrap_or(false)) {
                let pl = crate::icons::current_pal(ui);
                let msg = if p.query_timeout_secs > 0 {
                    format!("Aviso: este tempo limite cancela automaticamente a execução da query se ela ultrapassar {} s.", p.query_timeout_secs)
                } else {
                    "Aviso: tempo limite em 0 s desativa o cancelamento automático de queries por tempo.".to_string()
                };
                egui::Frame::new()
                    .fill(pl.warn.gamma_multiply(0.14))
                    .stroke(egui::Stroke::new(1.0, pl.warn.gamma_multiply(0.5)))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(msg).small().color(pl.warn));
                    });
            }
        }
        "max_rows" => {
            crate::icons::setting_row(ui, "Linhas por página de resultado", "Tamanho padrão de cada bloco buscado no grid de dados.", divider, |ui| {
                let mut n = p.max_rows as u32;
                ui.add(egui::DragValue::new(&mut n).range(1..=1_000_000));
                p.max_rows = n as usize;
            });
            if p.max_rows > 200 {
                let pl = crate::icons::current_pal(ui);
                egui::Frame::new()
                    .fill(pl.warn.gamma_multiply(0.14))
                    .stroke(egui::Stroke::new(1.0, pl.warn.gamma_multiply(0.5)))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new("Atenção: valores acima de 200 aumentam o consumo de memória e podem causar lentidão no grid.").small().color(pl.warn));
                    });
            }
        }
        "null_text" => {
            crate::icons::setting_row(ui, "Texto para NULL", "Rótulo exibido nas células nulas da grade de resultados.", divider, |ui| {
                ui.add(egui::TextEdit::singleline(&mut p.null_text).font(egui::TextStyle::Monospace).desired_width(110.0));
            });
        }
        "default_auto_commit" => {
            let desc = if p.default_auto_commit {
                "Atenção: novas conexões confirmam cada instrução na hora, sem Rollback."
            } else {
                "Novas conexões iniciam com confirmação explícita ou modo inteligente."
            };
            crate::icons::setting_row(ui, "Auto-commit em novas conexões", desc, divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.default_auto_commit);
            });
        }
        "confirm_auto_commit" => {
            crate::icons::setting_row(ui, "Confirmar ao mudar para Auto commit", "Exibe aviso antes de ativar Auto-commit em uma conexão aberta.", divider, |ui| {
                crate::icons::toggle_switch(ui, &mut p.confirm_auto_commit);
            });
        }
        _ => {}
    }
}

fn prefs_search_results(ui: &mut egui::Ui, p: &mut crate::store::Prefs, query: &str) {
    let matches = filter_pref_items(query);
    let q = query.to_lowercase();
    let sc_matches: Vec<(&str, &str)> = SHORTCUTS_LIST.iter().copied().filter(|(k, d)| k.to_lowercase().contains(&q) || d.to_lowercase().contains(&q)).collect();
    if matches.is_empty() && sc_matches.is_empty() {
        ui.label(RichText::new("Nenhuma configuração encontrada para essa busca.").weak());
        return;
    }
    let pl = crate::icons::current_pal(ui);
    for item in matches {
        crate::icons::section_card(ui, "", |ui| {
            ui.horizontal(|ui| {
                crate::icons::chip(ui, Some(prefs_tab_icon(item.tab)), item.tab.label(), pl.accent);
            });
            ui.add_space(6.0);
            render_pref_item(ui, p, item.id, false);
        });
        ui.add_space(8.0);
    }
    if !sc_matches.is_empty() {
        crate::icons::section_card_header(ui, "Atalhos correspondentes", "Aba Atalhos", |ui| {
            egui::Grid::new("sc_search_grid").striped(true).num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
                for (k, d) in sc_matches {
                    ui.label(RichText::new(k).monospace().strong().color(pl.accent));
                    ui.label(d);
                    ui.end_row();
                }
            });
        });
    }
}

fn prefs_tab_general(ui: &mut egui::Ui, p: &mut crate::store::Prefs) {
    crate::icons::section_card_header(ui, "Aparência & Estilo visual", "Escolha o preset de superfície e a polaridade de cor", |ui| {
        render_pref_item(ui, p, "dark", false);
        ui.add_space(8.0);
        render_pref_item(ui, p, "ui_style", false);
    });
    ui.add_space(10.0);
    crate::icons::section_card_header(ui, "Tipografia", "Tamanhos independentes para Interface, Editor SQL e Grid", |ui| {
        render_pref_item(ui, p, "font_size", false);
        render_pref_item(ui, p, "editor_font_size", true);
        render_pref_item(ui, p, "grid_font_size", true);
        if p.editor_font_size.is_some() || p.grid_font_size.is_some() {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Igualar à interface").clicked() {
                        p.editor_font_size = None;
                        p.grid_font_size = None;
                    }
                });
            });
        }
    });
    ui.add_space(10.0);
    crate::icons::section_card_header(ui, "Sessão & Histórico", "Confirmação ao sair, restauração de abas e retenção local", |ui| {
        render_pref_item(ui, p, "confirm_exit", false);
        render_pref_item(ui, p, "restore_tabs", true);
        render_pref_item(ui, p, "history_days", true);
        render_pref_item(ui, p, "history_page", true);
    });
    ui.add_space(10.0);
    crate::icons::section_card_header(ui, "Arquivos & Scripts", "Localização padrão e versionamento", |ui| {
        render_pref_item(ui, p, "scripts_dir", false);
    });
}

fn prefs_tab_editor(ui: &mut egui::Ui, p: &mut crate::store::Prefs) {
    crate::icons::section_card_header(ui, "Comportamento & Autocomplete", "Assistentes de digitação, parâmetros e destaque", |ui| {
        render_pref_item(ui, p, "ac_auto_popup", false);
        render_pref_item(ui, p, "ac_insert_single", true);
        render_pref_item(ui, p, "auto_close_pairs", true);
        render_pref_item(ui, p, "hl_metadata", true);
        render_pref_item(ui, p, "params_enabled", true);
        render_pref_item(ui, p, "vars_enabled", true);
    });
    ui.add_space(10.0);
    crate::icons::section_card_header(ui, "Formatação & Delimitador", "Regras do formatador SQL e separador de comandos", |ui| {
        render_pref_item(ui, p, "keyword_upper", false);
        render_pref_item(ui, p, "statement_delimiter", true);
    });
    ui.add_space(10.0);
    crate::icons::section_card_header(ui, &format!("Cores de sintaxe (tema {})", if p.dark { "escuro" } else { "claro" }), "Personalize por categoria com prévia ao vivo", |ui| {
        sql_colors_ui(ui, p);
    });
}

fn prefs_tab_exec_grid(ui: &mut egui::Ui, p: &mut crate::store::Prefs) {
    crate::icons::section_card_header(ui, "Execução de consultas", "Limites e cancelamento automático", |ui| {
        render_pref_item(ui, p, "query_timeout_secs", false);
    });
    ui.add_space(10.0);
    crate::icons::section_card_header(ui, "Grade de resultados", "Paginação e representação de valores nulos", |ui| {
        render_pref_item(ui, p, "max_rows", false);
        render_pref_item(ui, p, "null_text", true);
    });
}

fn prefs_tab_connections(ui: &mut egui::Ui, p: &mut crate::store::Prefs) {
    crate::icons::section_card_header(ui, "Transações", "Modo padrão e proteção contra confirmações acidentais", |ui| {
        render_pref_item(ui, p, "default_auto_commit", false);
        render_pref_item(ui, p, "confirm_auto_commit", true);
    });
}

fn is_modifier_key(key: egui::Key) -> bool {
    matches!(
        key,
        egui::Key::ShiftLeft
            | egui::Key::ShiftRight
            | egui::Key::ControlLeft
            | egui::Key::ControlRight
            | egui::Key::AltLeft
            | egui::Key::AltRight
            | egui::Key::SuperLeft
            | egui::Key::SuperRight
    )
}

fn prefs_tab_shortcuts(ui: &mut egui::Ui, p: &mut crate::store::Prefs) {
    let pl = crate::icons::current_pal(ui);
    let cap_id = egui::Id::new("sc_capturing");
    let conf_id = egui::Id::new("sc_conflict");
    let mut capturing = ui.ctx().data(|d| d.get_temp::<Option<crate::store::ShortcutAction>>(cap_id)).flatten();
    let mut conflict = ui.ctx().data(|d| d.get_temp::<Option<(crate::store::ShortcutAction, crate::store::KeyBind, crate::store::ShortcutAction)>>(conf_id)).flatten();

    if let Some(act) = capturing {
        let (events, held) = ui.ctx().input(|i| (i.events.clone(), i.modifiers));
        for ev in events {
            if let egui::Event::Key { key, pressed: true, modifiers, .. } = ev {
                if key == egui::Key::Escape {
                    capturing = None;
                    break;
                }
                if key == egui::Key::Tab || is_modifier_key(key) {
                    continue;
                }
                let ctrl = modifiers.command || modifiers.ctrl || held.command || held.ctrl;
                let shift = modifiers.shift || held.shift;
                let alt = modifiers.alt || held.alt;
                let bind = crate::store::KeyBind::new(ctrl, shift, alt, key);
                if let Some(other) = p.shortcut_conflict(act, &bind) {
                    conflict = Some((act, bind, other));
                } else {
                    if bind == act.default_bind() {
                        p.shortcuts.remove(act.key_id());
                    } else {
                        p.shortcuts.insert(act.key_id().to_string(), bind);
                    }
                    conflict = None;
                }
                capturing = None;
                break;
            }
        }
    }

    if let Some((target, bind, other)) = conflict.clone() {
        egui::Frame::new()
            .fill(pl.warn.gamma_multiply(0.14))
            .stroke(egui::Stroke::new(1.0, pl.warn.gamma_multiply(0.55)))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("Conflito: {} já está atribuído a \"{}\".", bind.format_label(), other.label())).color(pl.warn));
                    if ui.small_button("Trocar mesmo assim").clicked() {
                        let prev = p.shortcut_for(target);
                        if prev == other.default_bind() {
                            p.shortcuts.remove(other.key_id());
                        } else {
                            p.shortcuts.insert(other.key_id().to_string(), prev);
                        }
                        if bind == target.default_bind() {
                            p.shortcuts.remove(target.key_id());
                        } else {
                            p.shortcuts.insert(target.key_id().to_string(), bind);
                        }
                        conflict = None;
                    }
                    if ui.small_button("Cancelar").clicked() {
                        conflict = None;
                    }
                });
            });
        ui.add_space(8.0);
    }

    crate::icons::section_card_header(ui, "Atalhos globais (editáveis)", "Clique em Editar e pressione a nova combinação", |ui| {
        if !p.shortcuts.is_empty() {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Restaurar todos").clicked() {
                        p.shortcuts.clear();
                        capturing = None;
                        conflict = None;
                    }
                });
            });
            ui.add_space(4.0);
        }
        egui::Grid::new("sc_edit_grid").striped(true).num_columns(3).spacing([20.0, 8.0]).show(ui, |ui| {
            for act in crate::store::ShortcutAction::ALL {
                let is_cap = capturing == Some(act);
                let is_custom = p.shortcuts.contains_key(act.key_id());
                ui.label(act.label());
                if is_cap {
                    crate::icons::chip(ui, None, "Pressione uma tecla… (Esc cancela)", pl.warn);
                } else {
                    ui.label(RichText::new(p.shortcut_text(act)).monospace().strong().color(if is_custom { pl.warn } else { pl.accent }));
                }
                ui.horizontal(|ui| {
                    if ui.small_button(if is_cap { "Cancelar" } else { "Editar" }).clicked() {
                        capturing = if is_cap { None } else { Some(act) };
                        conflict = None;
                    }
                    if is_custom && ui.small_button("Padrão").clicked() {
                        p.shortcuts.remove(act.key_id());
                        if capturing == Some(act) {
                            capturing = None;
                        }
                        conflict = None;
                    }
                });
                ui.end_row();
            }
        });
    });

    ui.add_space(10.0);
    crate::icons::section_card_header(ui, "Navegação fixa (interface e grade)", "Atalhos internos de diálogos, grade e autocomplete", |ui| {
        egui::Grid::new("sc_grid").striped(true).num_columns(2).spacing([24.0, 8.0]).show(ui, |ui| {
            for (k, d) in SHORTCUTS_LIST {
                ui.label(RichText::new(*k).monospace().strong().color(pl.weak));
                ui.label(*d);
                ui.end_row();
            }
        });
    });

    ui.ctx().data_mut(|d| {
        d.insert_temp(cap_id, capturing);
        d.insert_temp(conf_id, conflict);
    });
}

fn sql_colors_ui(ui: &mut egui::Ui, p: &mut crate::store::Prefs) {
    use crate::theme::SqlCat;
    let dark = p.dark;
    ui.label(egui::RichText::new("Cada tema guarda suas próprias cores. Troque o tema para personalizar o outro.").small().weak());
    let defaults = crate::theme::default_sql_palette(dark);
    let colors = if dark { &mut p.sql_colors_dark } else { &mut p.sql_colors_light };
    egui::Grid::new("sql_colors_grid").num_columns(3).spacing([10.0, 4.0]).show(ui, |ui| {
        for cat in SqlCat::ALL {
            ui.label(cat.label());
            let mut c = crate::theme::sql_palette(colors, dark).get(cat);
            if egui::color_picker::color_edit_button_srgba(ui, &mut c, egui::color_picker::Alpha::OnlyBlend).changed() {
                let [r, g, b, a] = c.to_srgba_unmultiplied();
                colors.insert(cat.key().to_string(), [r, g, b, a]);
            }
            if colors.contains_key(cat.key()) && c != defaults.get(cat) {
                if ui.small_button("↺").on_hover_text("Restaurar a cor padrão").clicked() {
                    colors.remove(cat.key());
                }
            } else {
                colors.remove(cat.key());
                ui.label("");
            }
            ui.end_row();
        }
    });
    if ui.add_enabled(!colors.is_empty(), egui::Button::new("Restaurar padrão do tema")).clicked() {
        colors.clear();
    }
    ui.add_space(4.0);
    let pal = crate::theme::sql_palette(colors, dark);
    let mut names = crate::tabs::HlNames::default();
    names.tables.insert("clientes".into());
    names.columns.extend(["nome", "cidade", "id", "arquivo", "limite"].map(String::from));
    let job = crate::tabs::highlight(COLOR_SAMPLE, &pal, 13.0, f32::INFINITY, Some(&names));
    egui::Frame::new().fill(crate::icons::current_pal(ui).editor).inner_margin(8.0).corner_radius(4.0).show(ui, |ui| {
        ui.add(egui::Label::new(job).extend());
    });
}

/// Colour, icon and label of the connection badge, with a live preview.
fn appearance_editor(ui: &mut egui::Ui, cfg: &mut ConnConfig) {
    ui.vertical(|ui| {
        ui.horizontal_wrapped(|ui| {
            // preview
            let (rc, _) = ui.allocate_exact_size(egui::vec2(34.0, 24.0), egui::Sense::hover());
            crate::icons::conn_badge(ui.painter(), rc, &cfg.badge_style());
            let mut rgb = cfg.color.unwrap_or_else(|| {
                let (r, g, b) = cfg.kind.badge().1;
                [r, g, b]
            });
            if ui.color_edit_button_srgb(&mut rgb).changed() {
                cfg.color = Some(rgb);
            }
            for p in PALETTE {
                let (r, resp) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::click());
                ui.painter().rect_filled(r, 3.0, Color32::from_rgb(p[0], p[1], p[2]));
                if cfg.color == Some(p) {
                    ui.painter().rect_stroke(r.expand(1.5), 3.0, egui::Stroke::new(1.5, ui.visuals().strong_text_color()), egui::StrokeKind::Outside);
                }
                if resp.clicked() {
                    cfg.color = Some(p);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Ícone");
            for (name, icon) in crate::icons::PICKABLE {
                let selected = cfg.icon.as_deref() == Some(*name);
                let (r, resp) = ui.allocate_exact_size(egui::vec2(24.0, 22.0), egui::Sense::click());
                if selected || resp.hovered() {
                    ui.painter().rect_filled(r, 4.0, ui.visuals().widgets.hovered.bg_fill);
                }
                crate::icons::paint(ui.painter(), r.shrink(3.0), *icon, if selected { ui.visuals().strong_text_color() } else { ui.visuals().text_color() });
                if resp.on_hover_text(*name).clicked() {
                    cfg.icon = Some((*name).to_string());
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("ou rótulo (até 3 letras)");
            let mut label = cfg.icon.clone().filter(|i| crate::icons::icon_by_name(i).is_none()).unwrap_or_default();
            if ui.add(egui::TextEdit::singleline(&mut label).desired_width(50.0).char_limit(3)).changed() {
                cfg.icon = if label.trim().is_empty() { None } else { Some(label) };
            }
            if ui.button("Restaurar padrão").clicked() {
                cfg.reset_appearance();
            }
        });
    });
}

/// Folder of a new project: `~/Sqlion/<name>` until the user types another path.
fn suggest_project_dir(name: &str) -> String {
    let slug: String = name.trim().chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
    let home = std::env::var("HOME").unwrap_or_default();
    if slug.is_empty() || home.is_empty() {
        String::new()
    } else {
        format!("{}/Sqlion/{}", home, slug)
    }
}

fn project_form(ui: &mut egui::Ui, name: &mut String, dir: &mut String, dir_edited: &mut bool, msg: Option<&str>, help: &str, focus_name: bool) {
    ui.add(egui::Label::new(help).wrap());
    ui.add_space(4.0);
    ui.label("Nome do projeto");
    let r = ui.add(egui::TextEdit::singleline(name).desired_width(380.0));
    if focus_name {
        r.request_focus();
    }
    if r.changed() && !*dir_edited {
        *dir = suggest_project_dir(name);
    }
    ui.label("Pasta");
    if ui.add(egui::TextEdit::singleline(dir).hint_text("/caminho/da/pasta").desired_width(380.0)).changed() {
        *dir_edited = true;
    }
    if let Some(m) = msg {
        ui.colored_label(egui::Color32::from_rgb(210, 60, 60), m);
    }
}

#[cfg(test)]
mod dialog_nav_tests {
    use super::*;
    use crate::shared::Shared;
    use crate::store::Store;

    fn test_app(ctx: &egui::Context) -> App {
        let mut sh = Shared::new(Store::memory(), false, ctx.clone());
        sh.store.connections.push(ConnConfig::new(Kind::Sqlite));
        let cid = sh.store.connections[0].id.clone();
        let tab = crate::tabs::Tab {
            id: 1,
            kind: TabKind::Sql(Box::new(crate::tabs::SqlTab::new(Some(cid), "SELECT :id".into(), "Test".into()))),
        };
        App {
            sh,
            tabs: vec![tab],
            active: 0,
            dialog: None,
            last_dialog_disc: None,
            prefs_tab: crate::app::PrefsTab::General,
            prefs_search: String::new(),
            allow_close: false,
            nav_filter: String::new(),
            nav_sel: None,
            screenshot: None,
            frames: 0,
            shot_requested: false,
            toast: None,
            applied_theme: None,
            scripts_dir: std::path::PathBuf::new(),
            nav_w: 280.0,
            demo: true,
            git_cache: None,
            last_scripts_dir: std::path::PathBuf::new(),
            was_focused: true,
            session_saved: None,
        }
    }

    #[test]
    fn win_sized_allows_shrinking_with_scroll_area() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))),
            ..Default::default()
        };
        let mut rect = None;
        let mut out = ctx.run_ui(input, |ui| {
            let resp = win_sized(ui.ctx(), "Teste", [300.0, 180.0]).show(ui.ctx(), |ui| {
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    ui.label("conteudo largo ".repeat(10));
                });
            });
            rect = resp.map(|r| r.response.rect);
        });
        out.textures_delta.clear();
        let r = rect.unwrap();
        assert!(r.width() <= 340.0, "expected freely shrinkable width near 300, got {}", r.width());
    }

    #[test]
    fn escape_closes_modal_and_clears_params_state() {
        let ctx = egui::Context::default();
        let mut app = test_app(&ctx);
        app.dialog = Some(Dialog::Params {
            tab: 1,
            names: vec!["id".into()],
            vals: vec!["42".into()],
            stmts: vec!["SELECT :id".into()],
            new_tab: false,
        });
        let base = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0))),
            ..Default::default()
        };
        ctx.run_ui(base.clone(), |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        assert!(app.dialog.is_some());

        let mut esc = base;
        esc.events.push(egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        ctx.run_ui(esc, |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        assert!(app.dialog.is_none(), "Esc must close the open modal");
    }

    #[test]
    fn params_focuses_selects_all_and_submits_with_ctrl_enter() {
        let ctx = egui::Context::default();
        let mut app = test_app(&ctx);
        app.dialog = Some(Dialog::Params {
            tab: 1,
            names: vec!["id".into()],
            vals: vec!["999".into()],
            stmts: vec!["SELECT :id".into()],
            new_tab: false,
        });
        let base = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0))),
            ..Default::default()
        };
        // Frame 1 requests focus; Frame 2 sees gained_focus and selects all
        ctx.run_ui(base.clone(), |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        ctx.run_ui(base.clone(), |ui| app.dialogs(ui.ctx())).textures_delta.clear();

        let focused = ctx.memory(|m| m.focused());
        assert!(focused.is_some(), "first parameter input must be focused");
        let state = egui::TextEdit::load_state(&ctx, focused.unwrap()).expect("text edit state");
        let range = state.cursor.char_range().expect("char range");
        assert_eq!(range.sorted_cursors(), [egui::text::CCursor::new(0), egui::text::CCursor::new(3)]);

        let mut submit = base;
        submit.events.push(egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        });
        ctx.run_ui(submit, |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        assert!(app.dialog.is_none(), "Ctrl+Enter must submit and close Params");
        assert_eq!(app.sh.param_vals, vec![("id".to_string(), "999".to_string())]);
    }

    #[test]
    fn prefs_renders_all_five_tabs_and_search_matches_across_tabs() {
        let null_matches = filter_pref_items("NULL");
        assert_eq!(null_matches.len(), 1);
        assert_eq!(null_matches[0].tab, crate::app::PrefsTab::ExecutionGrid);

        let aero_matches = filter_pref_items("Aero");
        assert_eq!(aero_matches.len(), 1);
        assert_eq!(aero_matches[0].tab, crate::app::PrefsTab::General);

        let commit_matches = filter_pref_items("commit");
        assert!(commit_matches.iter().any(|m| m.tab == crate::app::PrefsTab::Connections));

        let ctx = egui::Context::default();
        let mut app = test_app(&ctx);
        app.dialog = Some(Dialog::Prefs);
        let base = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))),
            ..Default::default()
        };
        for tab in crate::app::PrefsTab::ALL {
            app.prefs_tab = tab;
            ctx.run_ui(base.clone(), |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        }
        app.prefs_search = "NULL".into();
        ctx.run_ui(base, |ui| app.dialogs(ui.ctx())).textures_delta.clear();
    }

    #[test]
    fn export_preview_updates_with_format_and_delimiter() {
        let qr = QueryResult {
            columns: vec!["id".into(), "nome".into()],
            rows: vec![vec![Some("1".into()), Some("Ana".into())]],
            ..Default::default()
        };
        let mut opts = ExportOptions::default();
        assert!(export_preview(Some(&qr), &opts, Kind::Sqlite).contains("1,Ana"));
        opts.delimiter = ";".into();
        assert!(export_preview(Some(&qr), &opts, Kind::Sqlite).contains("1;Ana"));
        opts.format = Format::Json;
        let json_prev = export_preview(Some(&qr), &opts, Kind::Sqlite);
        assert!(json_prev.contains("\"nome\"") && json_prev.contains("\"Ana\""));
    }

    #[test]
    fn general_prefs_search_finds_new_items_and_tabs_render() {
        assert!(filter_pref_items("Confirmar ao sair").iter().any(|i| i.id == "confirm_exit"));
        assert!(filter_pref_items("Editor SQL").iter().any(|i| i.id == "editor_font_size"));
        assert!(filter_pref_items("Itens por página").iter().any(|i| i.id == "history_page"));

        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, true, 14.0);
        let mut p = crate::store::Prefs::default();
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(820.0, 600.0))), time: Some(0.1), ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| {
            prefs_tab_general(ui, &mut p);
            prefs_tab_editor(ui, &mut p);
            prefs_tab_exec_grid(ui, &mut p);
            prefs_tab_connections(ui, &mut p);
            prefs_tab_shortcuts(ui, &mut p);
        });
        out.textures_delta.clear();
    }

    #[test]
    fn confirm_exit_dialog_esc_cancels_without_closing() {
        let ctx = egui::Context::default();
        let mut app = test_app(&ctx);
        app.sh.store.prefs.confirm_exit = true;
        app.dialog = Some(Dialog::ConfirmExit);
        let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024.0, 720.0))), time: Some(0.1), ..Default::default() };
        input.events.push(egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
        let mut out = ctx.run_ui(input, |ui| {
            app.dialogs(ui.ctx());
        });
        out.textures_delta.clear();
        assert!(app.dialog.is_none());
        assert!(!app.allow_close);
    }

    #[test]
    fn prefs_search_keeps_focus_after_first_character() {
        let ctx = egui::Context::default();
        let mut app = test_app(&ctx);
        app.dialog = Some(Dialog::Prefs);
        let base = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))),
            ..Default::default()
        };
        ctx.run_ui(base.clone(), |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        let search_id = egui::Id::new("prefs_search_input");
        ctx.memory_mut(|m| m.request_focus(search_id));

        let mut type_n = base.clone();
        type_n.events.push(egui::Event::Text("n".into()));
        ctx.run_ui(type_n, |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        assert_eq!(app.prefs_search, "n");
        assert!(ctx.memory(|m| m.has_focus(search_id)), "search field must keep focus after 1st char");

        let mut type_u = base;
        type_u.events.push(egui::Event::Text("u".into()));
        ctx.run_ui(type_u, |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        assert_eq!(app.prefs_search, "nu");
        assert!(ctx.memory(|m| m.has_focus(search_id)), "search field must keep focus after 2nd char");
    }

    #[test]
    fn shortcut_capture_accepts_key_and_esc_cancels_without_closing_prefs() {
        let ctx = egui::Context::default();
        let mut app = test_app(&ctx);
        app.dialog = Some(Dialog::Prefs);
        app.prefs_tab = crate::app::PrefsTab::Shortcuts;
        let cap_id = egui::Id::new("sc_capturing");
        ctx.data_mut(|d| d.insert_temp(cap_id, Some(crate::store::ShortcutAction::Execute)));

        // Esc cancels capture and keeps Preferences open
        let mut esc_in = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024.0, 720.0))),
            ..Default::default()
        };
        esc_in.events.push(egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
        ctx.run_ui(esc_in, |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        assert!(app.dialog.is_some(), "Preferences must stay open when Esc cancels capture");
        assert_eq!(ctx.data(|d| d.get_temp::<Option<crate::store::ShortcutAction>>(cap_id)).flatten(), None);

        // Modifier-only ControlLeft must NOT end capture
        ctx.data_mut(|d| d.insert_temp(cap_id, Some(crate::store::ShortcutAction::Execute)));
        let mut mod_in = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024.0, 720.0))),
            ..Default::default()
        };
        mod_in.events.push(egui::Event::Key { key: egui::Key::ControlLeft, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND });
        ctx.run_ui(mod_in, |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        assert_eq!(ctx.data(|d| d.get_temp::<Option<crate::store::ShortcutAction>>(cap_id)).flatten(), Some(crate::store::ShortcutAction::Execute));

        // Capture Ctrl+Shift+K for Execute
        let mut combo_in = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024.0, 720.0))),
            ..Default::default()
        };
        combo_in.events.push(egui::Event::Key { key: egui::Key::K, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT });
        ctx.run_ui(combo_in, |ui| app.dialogs(ui.ctx())).textures_delta.clear();
        assert_eq!(app.sh.store.prefs.shortcut_text(crate::store::ShortcutAction::Execute), "Ctrl+Shift+K");
    }

    #[test]
    fn custom_shortcut_dispatches_action_in_app() {
        let ctx = egui::Context::default();
        let mut app = test_app(&ctx);
        let f9 = crate::store::KeyBind::new(false, false, false, egui::Key::F9);
        app.sh.store.prefs.shortcuts.insert(crate::store::ShortcutAction::NewScript.key_id().into(), f9);
        let before_tabs = app.tabs.len();
        let mut f9_in = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024.0, 720.0))),
            ..Default::default()
        };
        f9_in.events.push(egui::Event::Key { key: egui::Key::F9, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
        ctx.run_ui(f9_in, |ui| {
            let c = ui.ctx().clone();
            app.frame_logic(&c, ui);
        }).textures_delta.clear();
        assert_eq!(app.tabs.len(), before_tabs + 1, "custom NewScript shortcut F9 opened a new tab");
    }
}
