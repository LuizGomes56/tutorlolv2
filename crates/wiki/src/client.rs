use {
    crate::{
        CANISBACK_ENDPOINT, DDRAGON_ENDPOINT, FileWrite, JsonRead, JsonWrite, LOL_LANGUAGE,
        MayFail, lol_version,
        riot::{RiotCdn, RiotCdnChampion, RiotCdnRune},
    },
    reqwest::{
        Client, StatusCode,
        header::{ACCEPT, ACCEPT_ENCODING, ACCEPT_LANGUAGE, HeaderMap, HeaderValue, USER_AGENT},
    },
    serde::{Deserialize, de::DeserializeOwned},
    serde_json::Value,
    std::{
        collections::{BTreeMap, BTreeSet, HashMap},
        fmt::Display,
        io::Write,
        path::Path,
        sync::Arc,
    },
    tokio::{sync::Semaphore, task::JoinHandle},
    types::Key,
};

#[derive(Copy, Clone)]
pub enum SaveTo<'a> {
    RiotChampions,
    RiotItems,
    RiotItemsDir,
    RiotChampionsDir,
    RiotRunes,
    RiotLangDir(&'a str),
    RiotRawChampions(&'a str),
    RiotCache(Tag, &'a (dyn Display + Send + Sync)),
    RiotChampionLanguages,
    /// Names of each item in every language, by riot id
    RiotItemLanguages,
    /// Names of each rune in every language, by riot id
    RiotRuneLanguages,
    RiotItemLangDir(&'a str),
    RiotRuneLangDir(&'a str),
    RiotLanguages,
    ImgChampion(&'a str),
    ImgAbility(&'a str, Key),
    ImgItem(&'a str),
    ImgCentered(&'a str, usize),
    ImgSplash(&'a str, usize),
    ImgRunes(usize),
    ImgMonster(&'a str),
}

pub use types::Tag;

impl<'a> SaveTo<'a> {
    pub fn path(&self) -> String {
        let img = "img/raw";

        match self {
            SaveTo::ImgChampion(s) => format!("{img}/champions/{s}.png"),
            SaveTo::ImgAbility(s, c) => format!("{img}/abilities/{s}{c:?}.png"),
            SaveTo::ImgItem(s) => format!("{img}/items/{s}.png"),
            SaveTo::ImgCentered(s, n) => format!("{img}/centered/{s}_{n}.jpg"),
            SaveTo::ImgSplash(s, n) => format!("{img}/splash/{s}_{n}.jpg"),
            SaveTo::ImgRunes(n) => format!("{img}/runes/{n}.png"),
            SaveTo::ImgMonster(s) => format!("{img}/monsters/{s}.png"),
            SaveTo::RiotCache(s, f) => format!("cache/riot/{s}/{f}.json"),
            SaveTo::RiotItems => "cache/riot/items.json".into(),
            SaveTo::RiotChampions => "cache/riot/champions.json".into(),
            SaveTo::RiotItemsDir => "cache/riot/items".into(),
            SaveTo::RiotChampionsDir => "cache/riot/champions".into(),
            SaveTo::RiotRunes => "cache/riot/runes.json".into(),
            SaveTo::RiotChampionLanguages => "cache/riot/champion_languages.json".into(),
            SaveTo::RiotItemLanguages => "cache/riot/item_languages.json".into(),
            SaveTo::RiotRuneLanguages => "cache/riot/rune_languages.json".into(),
            SaveTo::RiotItemLangDir(s) => format!("cache/riot/items_lang/{s}.json"),
            SaveTo::RiotRuneLangDir(s) => format!("cache/riot/runes_lang/{s}.json"),
            SaveTo::RiotLanguages => "cache/riot/languages.json".into(),
            SaveTo::RiotLangDir(s) => format!("cache/riot/champions_lang/{s}.json"),
            SaveTo::RiotRawChampions(s) => format!("cache/riot/raw_champions/{s}.json"),
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DDragon<'a> {
    Champion(&'a str),
    Passive(&'a str),
    Spell(&'a str),
    Item(&'a str),
    Rune(&'a str),
    Centered(&'a str, usize),
    Splash(&'a str, usize),
    Version,
    Riot(&'a str, Option<&'a str>),
}

impl<'a> DDragon<'a> {
    pub fn url(&self) -> String {
        let path_a = format_args!("{DDRAGON_ENDPOINT}/cdn");
        // Read only by the urls that depend on it, since the newest version is
        // fetched before the one in use is decided
        let path_b = || format!("{path_a}/{}/img", lol_version());

        match self {
            DDragon::Champion(s) => format!("{}/champion/{s}", path_b()),
            DDragon::Passive(s) => format!("{}/passive/{s}", path_b()),
            DDragon::Spell(s) => format!("{}/spell/{s}", path_b()),
            DDragon::Item(s) => format!("{}/item/{s}.png", path_b()),
            DDragon::Rune(s) => format!("{CANISBACK_ENDPOINT}/{s}"),
            DDragon::Centered(s, n) => format!("{path_a}/img/champion/centered/{s}_{n}.jpg"),
            DDragon::Splash(s, n) => format!("{path_a}/img/champion/splash/{s}_{n}.jpg"),
            DDragon::Version => format!("{DDRAGON_ENDPOINT}/api/versions.json"),
            DDragon::Riot(endpoint, language) => {
                let language = language.unwrap_or(LOL_LANGUAGE);
                let version = lol_version();
                format!("{path_a}/{version}/data/{language}/{endpoint}.json")
            }
        }
    }
}

/// Wrapper around [`reqwest::Client`] that adds methods to
/// download files and cache then to avoid repeated requests
#[derive(Clone)]
#[repr(transparent)]
pub struct HttpClient(Client);

/// An unsuccessful wiki response, kept distinct from transport failures.
#[derive(Debug)]
pub(crate) struct WikiStatusError {
    pub link: String,
    pub status: StatusCode,
}

impl std::fmt::Display for WikiStatusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[fetch] {} returned status {}", self.link, self.status)
    }
}

impl std::error::Error for WikiStatusError {}

impl From<Client> for HttpClient {
    fn from(value: Client) -> Self {
        Self(value)
    }
}

impl core::ops::Deref for HttpClient {
    type Target = Client;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl HttpClient {
    /// Downloads a wiki page and saves it to `save_to`, unless it is already cached.
    /// Unless `link` already requests the raw source, the page source is also
    /// downloaded with `?action=raw` and saved next to it with the `lua` extension
    pub async fn fetch(&self, save_to: impl AsRef<Path>, link: impl Display) -> MayFail<String> {
        let path = save_to.as_ref();
        let link = link.to_string();

        if !link.contains("action=raw") {
            let raw_path = path.with_extension("lua");
            let separator = if link.contains('?') { '&' } else { '?' };
            let raw_link = format!("{link}{separator}action=raw");

            // The raw source is only gathered for analysis for now, so a failure
            // here must not prevent the rendered page from being used
            if let Err(e) = self.fetch_raw(&raw_path, &raw_link).await {
                eprintln!("[error] Failed to fetch raw source {raw_link}: {e:?}");
            }
        }

        self.fetch_wiki(path, &link, false).await
    }

    /// Downloads the raw source of `link` to `path`. The rendered page follows a
    /// redirect, but the raw source is only the redirect line, so the source of its
    /// target is saved in its place, as for pages renamed on the wiki
    pub(crate) async fn fetch_raw(&self, path: &Path, link: &str) -> MayFail {
        let src = self.fetch_wiki(path, link, true).await?;

        if let Some(target) = Self::redirect_target(&src) {
            std::fs::remove_file(path)?;
            self.fetch_wiki(path, &format!("{target}?action=raw"), true)
                .await?;
        }

        Ok(())
    }

    /// Link of the page a `#REDIRECT [[Page]]` source points to, written as the wiki
    /// writes its links, such as `Template:Data_Mel/Radiant_Barrage`. `None` for a
    /// source that does not redirect
    pub fn redirect_target(src: &str) -> Option<String> {
        let src = src.trim_start();
        let rest = src
            .get(..9)
            .filter(|start| start.eq_ignore_ascii_case("#redirect"))
            .map(|_| &src[9..])?;

        let (_, rest) = rest.split_once("[[")?;
        let (page, _) = rest.split_once("]]")?;
        let page = page.split(['#', '|']).next()?;

        let link = page
            .split(':')
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(":")
            .replace(' ', "_");

        (!link.is_empty()).then_some(link)
    }

    /// Downloads `https://wiki.leagueoflegends.com/en-us/{link}` to `path`, or reads
    /// `path` if it already exists. If `check_status` is set, error statuses are
    /// rejected so they never get cached
    async fn fetch_wiki(&self, path: &Path, link: &str, check_status: bool) -> MayFail<String> {
        crate::bundle::record(path);

        if let Ok(this) = std::fs::exists(path)
            && this
        {
            println!("[exists] {path:?}");
            return crate::read_to_string(path);
        }

        // A page missing when the bundle was made is missing again offline
        if crate::bundle::is_offline() && crate::bundle::was_missing(path) {
            return Err(WikiStatusError {
                link: link.to_string(),
                status: StatusCode::NOT_FOUND,
            }
            .into());
        }

        crate::bundle::require_online(format_args!("{path:?} ({link})"))?;

        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }

        let url = format!("https://wiki.leagueoflegends.com/en-us/{link}");

        let request = async |url: &str| -> MayFail<(StatusCode, String)> {
            let response = self.get(url).send().await?;
            Ok((response.status(), response.text().await?))
        };

        let (mut status, mut bytes) = request(&url).await?;

        if status == StatusCode::TOO_MANY_REQUESTS || bytes.contains("Too many requests") {
            eprintln!("[error] Too many requests, trying again in 500ms");
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            (status, bytes) = request(&url).await?;
        }

        if check_status && !status.is_success() {
            return Err(WikiStatusError {
                link: link.to_string(),
                status,
            }
            .into());
        }

        println!("[fetch] {link} -> {path:?}");

        let mut file = std::fs::File::create(path)?;
        file.write_all(bytes.as_bytes())?;
        file.flush()?;

        Ok(bytes)
    }

    /// Creates a new instance of [`HttpClient`]
    pub fn new() -> Self {
        let mut headers = HeaderMap::new();

        for (key, val) in [
            (
                USER_AGENT,
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
            ),
            (ACCEPT, "application/json, text/plain, */*"),
            (ACCEPT_LANGUAGE, "en-US,en;q=0.9"),
            (ACCEPT_ENCODING, "gzip, deflate"),
        ] {
            headers.insert(key, HeaderValue::from_static(val));
        }

        Self(
            reqwest::Client::builder()
                .default_headers(headers)
                .cookie_store(true)
                .build()
                .unwrap(),
        )
    }

    pub async fn download_images(&self) -> MayFail {
        self.download_arts_img().await?;
        self.download_items_img().await?;
        self.download_runes_img().await?;
        self.download_monsters_img().await?;
        self.download_general_img().await
    }

    /// Downloads some url and saves to a file if it doesn't already exist. If it does,
    /// a message is printed to the console and an empty result is returned
    pub async fn download(&self, url: impl AsRef<str>, save_to: impl AsRef<Path>) -> MayFail {
        let url = url.as_ref();
        let save_to = save_to.as_ref();

        crate::bundle::record(save_to);

        match save_to.try_exists() {
            Ok(true) => {
                println!("[exists] {save_to:?}");
                Ok(())
            }
            Ok(false) => {
                crate::bundle::require_online(format_args!("{save_to:?} ({url})"))?;
                println!("[download] {url}");

                match self.get(url).send().await {
                    Ok(response) => {
                        let bytes = response.bytes().await?;

                        const ERROR_TAG: &[u8] = b"<Code>AccessDenied</Code>";

                        if bytes.windows(ERROR_TAG.len()).any(|w| w == ERROR_TAG) {
                            return JsonWrite::write_file(&([] as [Value; 0]), save_to);
                        }

                        bytes.write_file(save_to)
                    }
                    Err(e) => {
                        println!("[error] {e}");
                        Err(e.into())
                    }
                }
            }
            Err(e) => {
                println!("[error] Unknown error on method Path::try_exists() for {save_to:?}: {e}");
                Err(e.into())
            }
        }
    }

    async fn parallel_task<T, F, Fut>(&self, limit: usize, dir: SaveTo<'_>, f: F) -> MayFail
    where
        T: DeserializeOwned,
        F: FnOnce(Self, String, T) -> Fut + 'static + Copy + Send + Sync,
        Fut: Future<Output = MayFail> + Send,
    {
        let entries = crate::read_dir(dir.path())?;
        let (lower, upper) = entries.size_hint();
        let mut futures = Vec::with_capacity(upper.unwrap_or(lower));
        let semaphore = Arc::new(Semaphore::new(limit));

        for entry in entries {
            let semaphore = semaphore.clone();
            let client = self.clone();
            let task = tokio::task::spawn(async move {
                let _permit = semaphore.acquire().await.unwrap();
                if let Err(e) = async || -> MayFail {
                    let path = entry.path();
                    let name = path.file_stem().ok_or("Can't recover system file name")?;
                    let enumv = name.to_string_lossy();
                    let bytes = crate::read(&path)?;
                    let value = serde_json::from_slice::<T>(&bytes)?;
                    f(client, enumv.into(), value).await
                }()
                .await
                {
                    println!("[error] Joining parallel future: {e:?}");
                }
            });
            futures.push(task);
        }

        for future in futures {
            if let Err(e) = future.await {
                println!("Failed to join future: {e:?}")
            }
        }

        Ok(())
    }

    /// Downloads the portrait of every monster from the wiki, as Riot has none, named
    /// by its variant of `Monster`, as `img/raw/monsters/BaronNashor.png`. Reads the
    /// files from `cache/wiki/monsters/full.json`, see [`crate::monsters`]
    pub async fn download_monsters_img(&self) -> MayFail {
        use heck::ToUpperCamelCase;

        println!("Called fn [download_monsters_img]");

        for (name, monster) in crate::monsters::read()? {
            let Some(file) = monster.image else {
                println!("[skipped] {name} has no image");
                continue;
            };

            let url = format!(
                "https://wiki.leagueoflegends.com/en-us/Special:FilePath/{}",
                file.replace(' ', "_")
            );

            self.download(url, SaveTo::ImgMonster(&name.to_upper_camel_case()).path())
                .await?;
        }

        Ok(())
    }

    /// Downloads the images of champions, their abilities and passives.
    /// Skips images that have already been downloaded
    pub async fn download_general_img(&self) -> MayFail {
        println!("Called fn [download_general_img]");

        self.parallel_task(
            20,
            SaveTo::RiotChampionsDir,
            async move |client, _, champion: RiotCdnChampion| {
                let champion_id = &champion.id;

                client
                    .download(
                        DDragon::Champion(&champion.image.full).url(),
                        SaveTo::ImgChampion(champion_id).path(),
                    )
                    .await?;

                client
                    .download(
                        DDragon::Passive(&champion.passive.image.full).url(),
                        SaveTo::ImgAbility(champion_id, Key::P).path(),
                    )
                    .await?;

                for (index, spell) in champion.spells.into_iter().enumerate() {
                    client
                        .download(
                            DDragon::Spell(&spell.image.full).url(),
                            SaveTo::ImgAbility(
                                champion_id,
                                [Key::Q, Key::W, Key::E, Key::R][index],
                            )
                            .path(),
                        )
                        .await?;
                }

                Ok(())
            },
        )
        .await
    }

    /// Downloads the images of all items in the cached data. Skips the ones
    /// that have already been downloaded, and does not skip the ones that
    /// throw an error
    pub async fn download_items_img(&self) -> MayFail {
        println!("Called fn [download_items_img]");

        self.parallel_task(
            32,
            SaveTo::RiotItemsDir,
            async move |client, item_id, _: Value| {
                client
                    .download(
                        DDragon::Item(&item_id).url(),
                        SaveTo::ImgItem(&item_id).path(),
                    )
                    .await
            },
        )
        .await
    }

    /// Downloads the images of splash and centered arts for all champions and
    /// every skin available in the current patch. Skips the ones that emit an error
    pub async fn download_arts_img(&self) -> MayFail {
        println!("Called fn [download_arts_img]");

        self.parallel_task(
            16,
            SaveTo::RiotChampionsDir,
            async move |client, champion_id, champion: RiotCdnChampion| {
                for skin in champion.skins {
                    let num = skin.num;

                    if skin.parent_skin.is_some() {
                        continue;
                    }

                    for i in [false, true] {
                        let (url, save_to) = match i {
                            false => (
                                DDragon::Splash(&champion_id, num).url(),
                                SaveTo::ImgSplash(&champion_id, num).path(),
                            ),
                            true => (
                                DDragon::Centered(&champion_id, num).url(),
                                SaveTo::ImgCentered(&champion_id, num).path(),
                            ),
                        };

                        let _ = client.download(url, save_to).await;
                    }
                }

                Ok(())
            },
        )
        .await
    }

    /// Downloads the images of every rune, rune-tree and icon
    pub async fn download_runes_img(&self) -> MayFail {
        println!("Called fn [download_runes_img]");

        let path = SaveTo::RiotRunes.path();

        for rune in Vec::<RiotCdnRune>::from_file(&path)? {
            let mut icon_map = vec![(rune.id, rune.icon)];

            for slot in rune.slots {
                for rune in slot.runes {
                    icon_map.push((rune.id, rune.icon));
                }
            }

            for (rune_id, rune_icon) in icon_map {
                let _ = self
                    .download(
                        DDragon::Rune(&rune_icon).url(),
                        SaveTo::ImgRunes(rune_id).path(),
                    )
                    .await;
            }
        }

        Ok(())
    }

    /// Fetches the latest version of League of Legends, returning
    /// the current patch version as a string
    pub async fn fetch_version(&self) -> MayFail<String> {
        crate::bundle::require_online("the newest game version")?;

        Ok(self
            .get(DDragon::Version.url())
            .send()
            .await?
            .json::<Vec<String>>()
            .await?
            .first()
            .ok_or("Version not found")?
            .to_owned())
    }

    /// Updates files in `cache/riot` with the corresponding ones in the patch determined by [`lol_version`]
    pub async fn update_riot_cache(&self) -> MayFail {
        self.download(
            DDragon::Riot("champion", None).url(),
            SaveTo::RiotChampions.path(),
        )
        .await?;

        let champions_json = RiotCdn::<String, Value>::from_file(SaveTo::RiotChampions.path())?;

        let champion_ids = champions_json
            .data
            .keys()
            .map(ToString::to_string)
            .collect::<Vec<String>>();

        let mut champions_futures = Vec::<JoinHandle<_>>::new();
        let semaphore = Arc::new(Semaphore::new(16));

        for champion_id in champion_ids.clone() {
            let client = self.clone();
            let semaphore = semaphore.clone();

            champions_futures.push(tokio::spawn(async move {
                let _permit = semaphore.acquire().await.unwrap();
                let save_to = SaveTo::RiotRawChampions(&champion_id).path();

                client
                    .download(
                        DDragon::Riot(&format!("champion/{champion_id}"), None).url(),
                        &save_to,
                    )
                    .await
                    .unwrap();

                let champion_data = RiotCdn::<String, Value>::from_file(save_to).unwrap();

                champion_data
                    .data
                    .get(&champion_id)
                    .unwrap()
                    .write_file(SaveTo::RiotCache(Tag::Champions, &champion_id).path())
                    .unwrap();
            }));
        }

        for future in champions_futures {
            if let Err(e) = future.await {
                println!("[error] [champions] Task join error: {e:?}");
            }
        }

        let items_path = SaveTo::RiotItems.path();

        self.download(DDragon::Riot("item", None).url(), &items_path)
            .await?;

        let items_json = RiotCdn::<u32, Value>::from_file(items_path)?;

        for (item_id, item_data) in items_json.data {
            item_data.write_file(SaveTo::RiotCache(Tag::Items, &item_id).path())?;
        }

        self.download(
            DDragon::Riot("runesReforged", None).url(),
            SaveTo::RiotRunes.path(),
        )
        .await?;

        self.update_language_cache().await?;
        let languages = Vec::<String>::from_file(SaveTo::RiotLanguages.path())?;

        let mut languages_data = BTreeMap::<String, BTreeSet<String>>::from_iter(
            champion_ids
                .into_iter()
                .map(|champion_id| (champion_id, BTreeSet::new())),
        );

        let mut languages_future = Vec::new();

        for language in languages {
            let champion_file = SaveTo::RiotLangDir(&language).path();
            let item_file = SaveTo::RiotItemLangDir(&language).path();
            let rune_file = SaveTo::RiotRuneLangDir(&language).path();
            let client = self.clone();

            languages_future.push(tokio::spawn(async move {
                for (name, file) in [
                    ("champion", &champion_file),
                    ("item", &item_file),
                    ("runesReforged", &rune_file),
                ] {
                    client
                        .download(DDragon::Riot(name, Some(&language)).url(), file)
                        .await
                        .unwrap();
                }

                #[derive(Deserialize)]
                struct NameField {
                    name: String,
                }

                #[derive(Deserialize)]
                struct RuneTree {
                    slots: Vec<RuneSlot>,
                }

                #[derive(Deserialize)]
                struct RuneSlot {
                    runes: Vec<RuneName>,
                }

                #[derive(Deserialize)]
                struct RuneName {
                    id: u32,
                    name: String,
                }

                let champion_lang = RiotCdn::<String, NameField>::from_file(champion_file).unwrap();
                let item_lang = RiotCdn::<u32, NameField>::from_file(item_file).unwrap();
                let rune_lang = Vec::<RuneTree>::from_file(rune_file).unwrap();

                let champions = champion_lang
                    .data
                    .into_iter()
                    .map(|(champion_id, field)| (champion_id, field.name))
                    .collect::<HashMap<_, _>>();

                let items = item_lang
                    .data
                    .into_iter()
                    .map(|(item_id, field)| (item_id, field.name))
                    .collect::<Vec<_>>();

                let runes = rune_lang
                    .into_iter()
                    .flat_map(|tree| tree.slots)
                    .flat_map(|slot| slot.runes)
                    .map(|rune| (rune.id, rune.name))
                    .collect::<Vec<_>>();

                (champions, items, runes)
            }))
        }

        let mut item_languages = BTreeMap::<u32, BTreeSet<String>>::new();
        let mut rune_languages = BTreeMap::<u32, BTreeSet<String>>::new();

        for future in languages_future {
            if let Ok((champions, items, runes)) = future.await {
                for (champion_id, champion_name) in champions {
                    languages_data
                        .entry(champion_id)
                        .or_default()
                        .insert(champion_name);
                }

                for (item_id, name) in items {
                    item_languages.entry(item_id).or_default().insert(name);
                }

                for (rune_id, name) in runes {
                    rune_languages.entry(rune_id).or_default().insert(name);
                }
            }
        }

        item_languages.write_file(SaveTo::RiotItemLanguages.path())?;
        rune_languages.write_file(SaveTo::RiotRuneLanguages.path())?;
        languages_data.write_file(SaveTo::RiotChampionLanguages.path())
    }

    /// Fetches the available languages in league of legends and saves them to
    /// the appropriate cache location
    pub async fn update_language_cache(&self) -> MayFail {
        self.download(
            format!("{DDRAGON_ENDPOINT}/cdn/languages.json"),
            SaveTo::RiotLanguages.path(),
        )
        .await
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}
