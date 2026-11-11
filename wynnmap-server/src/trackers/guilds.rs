use std::{collections::HashMap, sync::Arc, time::Duration};

use reqwest::header;
use serde::Deserialize;
use tokio::{sync::watch, try_join};
use tracing::{Instrument, error, info_span};
use uuid::Uuid;
use wynnmap_types::guild::Guild;

use crate::{
    readywatch::ReadyState,
    state::GuildState,
    trackers::util::{self, ResponseExt},
};

pub struct GuildTracker {
    client: reqwest::Client,

    ready: watch::Sender<ReadyState>,

    state: Arc<GuildState>,
}

impl GuildTracker {
    pub fn with_client(http_client: &reqwest::Client) -> Self {
        let (ready_tx, ready_rx) = watch::channel(ReadyState::Loading);

        Self {
            client: http_client.clone(),

            ready: ready_tx,

            state: GuildState {
                guilds: Default::default(),
                ready: ready_rx,
            }
            .into(),
        }
    }

    pub fn run(self) -> Arc<GuildState> {
        let state2 = self.state.clone();

        tokio::spawn(async move {
            let tracker = self;

            loop {
                let res = tracker.query_guilds().await;

                let waittime = match res {
                    Ok(_) => {
                        tracker.ready.send_replace(ReadyState::Ready);
                        Duration::from_hours(1)
                    }
                    Err(e) => {
                        error!(error = ?e, "Error occured while querying guilds");
                        Duration::from_mins(10)
                    }
                };

                tokio::time::sleep(waittime).await;
            }
        });

        state2
    }

    #[tracing::instrument(skip(self), err(Debug))]
    async fn query_guilds(&self) -> Result<(), util::RequestError> {
        let (wynn_guilds, wynntils_guilds): (HashMap<Arc<str>, WynnGuild>, Vec<WynntilsGuild>) =
            async {
                try_join!(
                    async {
                        let res = self
                            .client
                            .get("https://api.wynncraft.com/v3/guild/list/guild")
                            .header(header::ACCEPT, "application/json")
                            .send()
                            .await?;

                        res.parse_json().await
                    },
                    async {
                        let res = self
                            .client
                            .get("https://athena.wynntils.com/cache/get/guildList")
                            .header(header::ACCEPT, "application/json")
                            .send()
                            .await?;

                        res.parse_json().await
                    }
                )
            }
            .instrument(info_span!("fetch"))
            .await?;

        async {
            // acquire lock on the state
            let mut lock = self.state.guilds.write().await;

            // insert the guilds from wynn api
            for (name, gu) in wynn_guilds {
                let guild = Guild {
                    uuid: Some(gu.uuid),
                    name,
                    prefix: gu.prefix.clone(),
                    color: None,
                };

                lock.insert(gu.prefix, guild);
            }

            // insert colors from wynntils
            for guild in wynntils_guilds {
                if let Some(pfx) = guild.prefix
                    && let Some(gu) = lock.get_mut(&pfx)
                {
                    gu.color = guild.color;
                }
            }
        }
        .instrument(info_span!("update_state"))
        .await;

        Ok(())
    }
}

#[derive(Deserialize)]
struct WynnGuild {
    uuid: Uuid,
    prefix: Arc<str>,
}

#[derive(Deserialize)]
struct WynntilsGuild {
    prefix: Option<Arc<str>>,
    color: Option<Arc<str>>,
}
