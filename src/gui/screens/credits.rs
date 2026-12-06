//! Contributor credits loaded from the repository's versioned credits manifest.

use serde::Deserialize;
use std::sync::OnceLock;

use crate::gui::state::App;

#[derive(Debug, Deserialize)]
struct CreditsManifest {
    schema_version: u32,
    project: CreditsProject,
    contributors: Vec<Contributor>,
}

#[derive(Debug, Deserialize)]
struct CreditsProject {
    name: String,
}

#[derive(Debug, Deserialize)]
struct Contributor {
    name: String,
    roles: Vec<String>,
    contributions: Vec<String>,
    #[serde(default)]
    links: Vec<CreditLink>,
    #[serde(default)]
    sort_order: i32,
}

#[derive(Debug, Deserialize)]
struct CreditLink {
    label: String,
    url: String,
}

static CREDITS: OnceLock<Result<CreditsManifest, String>> = OnceLock::new();

impl App {
    pub(crate) fn ui_credits(&mut self, ui: &mut egui::Ui) {
        let manifest = CREDITS.get_or_init(|| {
            serde_json::from_str(include_str!("../../../credits/credits.json"))
                .map_err(|error| format!("Could not read the credits manifest: {error}"))
        });

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Credits");
            ui.label("The people who help make Zyro Client possible.");
            ui.add_space(8.0);

            match manifest {
                Ok(credits) if credits.schema_version == 1 => {
                    ui.heading(&credits.project.name);
                    ui.separator();

                    let mut contributors: Vec<&Contributor> =
                        credits.contributors.iter().collect();
                    contributors.sort_by_key(|person| person.sort_order);

                    for person in contributors {
                        ui.group(|ui| {
                            ui.heading(&person.name);

                            if !person.roles.is_empty() {
                                ui.horizontal_wrapped(|ui| {
                                    for role in &person.roles {
                                        ui.label(
                                            egui::RichText::new(role)
                                                .strong()
                                                .color(ui.visuals().hyperlink_color),
                                        );
                                    }
                                });
                            }

                            for contribution in &person.contributions {
                                ui.label(format!("• {contribution}"));
                            }

                            if !person.links.is_empty() {
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    for link in &person.links {
                                        ui.hyperlink_to(&link.label, &link.url);
                                    }
                                });
                            }
                        });
                        ui.add_space(6.0);
                    }
                }
                Ok(credits) => {
                    ui.colored_label(
                        egui::Color32::YELLOW,
                        format!(
                            "Unsupported credits manifest version: {}",
                            credits.schema_version
                        ),
                    );
                }
                Err(error) => {
                    ui.colored_label(egui::Color32::LIGHT_RED, error);
                }
            }
        });
    }
}
