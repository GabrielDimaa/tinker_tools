//! Diário: commits do usuário nos repositórios locais.
use crate::process::{command, run, stderr};
use crate::pulls::gh;
use serde::Serialize;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    thread,
};

#[derive(Debug, Serialize)]
pub struct Journal {
    /// Quantos repositórios foram lidos, com ou sem commits no período.
    pub scanned: usize,
    pub repos: Vec<Repo>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Repo {
    pub name: String,
    pub path: PathBuf,
    /// Do mais antigo para o mais novo.
    pub commits: Vec<Commit>,
}

#[derive(Debug, Serialize)]
pub struct Commit {
    pub hash: String,
    /// Segundos desde 1970, na data de autoria: um rebase não muda o dia do trabalho.
    pub time: i64,
    pub subject: String,
    /// `dono/nome` no GitHub, só para commits já enviados: os outros abririam uma página inexistente.
    pub github: Option<String>,
}

/// E-mail que o GitHub usa nos commits feitos pelo site.
const GITHUB_NOREPLY: &str = "@users.noreply.github.com";
const MAX_DEPTH: u8 = 10;
/// Pastas do sistema, ignoradas só no primeiro nível de cada busca.
const SYSTEM: [&str; 5] = [
    "Windows",
    "Program Files",
    "Program Files (x86)",
    "ProgramData",
    "Library",
];
const PARALLEL: usize = 8;

/// Onde procurar repositórios: todos os discos locais no Windows, a pasta do usuário nos outros sistemas.
#[cfg(windows)]
pub fn roots(_home: PathBuf) -> Vec<PathBuf> {
    unsafe extern "system" {
        fn GetDriveTypeW(root: *const u16) -> u32;
    }
    const DRIVE_FIXED: u32 = 3; // deixa de fora unidades de rede, que podem demorar
    (b'A'..=b'Z')
        .filter(|&letter| {
            let root = [letter.into(), b':'.into(), b'\\'.into(), 0];
            // Seguro: a função só lê o texto, que termina em zero.
            unsafe { GetDriveTypeW(root.as_ptr()) == DRIVE_FIXED }
        })
        .map(|letter| PathBuf::from(format!("{}:\\", letter as char)))
        .collect()
}

#[cfg(not(windows))]
pub fn roots(home: PathBuf) -> Vec<PathBuf> {
    vec![home]
}

/// Commits com autoria em `since <= data < until`, em segundos desde 1970.
pub fn read(roots: &[PathBuf], since: i64, until: i64) -> Result<Journal, String> {
    run(command_version())?;
    let mut warnings = Vec::new();
    let mut paths = Vec::new();
    for root in roots {
        find_repos(root, MAX_DEPTH, &mut paths);
    }
    paths.sort();
    paths.dedup();

    let mut repos = Vec::new();
    let mut seen = HashSet::new();
    for chunk in paths.chunks(PARALLEL) {
        let results: Vec<_> = thread::scope(|scope| {
            let threads: Vec<_> = chunk
                .iter()
                .map(|path| scope.spawn(|| commits(path, since, until)))
                .collect();
            threads
                .into_iter()
                .map(|t| t.join().expect("a leitura do repositório falhou"))
                .collect()
        });
        for (path, result) in chunk.iter().zip(results) {
            match result {
                Ok(mut commits) => {
                    // Outro clone ou worktree do mesmo repositório traz os mesmos commits.
                    commits.retain(|c| seen.insert(c.hash.clone()));
                    if !commits.is_empty() {
                        repos.push(Repo {
                            name: name(path),
                            path: path.clone(),
                            commits,
                        });
                    }
                }
                Err(e) => warnings.push(format!("{}: {e}", path.display())),
            }
        }
    }
    Ok(Journal {
        scanned: paths.len(),
        repos,
        warnings,
    })
}

fn command_version() -> std::process::Command {
    let mut git = command("git");
    git.arg("--version");
    git
}

fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// Não entra em repositórios, links simbólicos nem pastas ocultas.
fn find_repos(folder: &Path, depth: u8, found: &mut Vec<PathBuf>) {
    // Em worktrees, `.git` é um arquivo.
    if folder.join(".git").exists() {
        return found.push(folder.into());
    }
    let Some(depth) = depth.checked_sub(1) else { return };
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let skipped = name.starts_with(['.', '$'])
            || ["node_modules", "AppData"].contains(&&*name)
            || (depth + 1 == MAX_DEPTH && SYSTEM.contains(&&*name));
        if !skipped && entry.file_type().is_ok_and(|t| t.is_dir()) {
            find_repos(&entry.path(), depth, found);
        }
    }
}

fn git(repo: &Path) -> std::process::Command {
    let mut git = command("git");
    git.arg("-C").arg(repo);
    git
}

fn commits(repo: &Path, since: i64, until: i64) -> Result<Vec<Commit>, String> {
    // Uma chamada só: no Windows, abrir um processo custa mais do que a leitura.
    let mut config = git(repo);
    config.args([
        "config",
        "--get-regexp",
        r"^(user\.(email|name)|remote\.origin\.url)$",
    ]);
    let config = String::from_utf8_lossy(&run(config)?.stdout).into_owned();
    // A configuração do repositório vem por último e vale sobre a global.
    let setting = |name: &str| {
        let mut values = config.lines().filter_map(|line| line.split_once(' '));
        values
            .rfind(|(key, _)| *key == name)
            .map_or("", |(_, value)| value)
    };
    let (my_email, my_name) = (setting("user.email"), setting("user.name"));
    if my_email.is_empty() {
        return Err("falta o e-mail do git. Rode git config --global user.email seu@email.com".into());
    }

    let mut log = git(repo);
    log.args([
        "-c",
        "log.showSignature=false",
        "log",
        "--exclude=refs/stash",
        "--all",
        "--no-merges",
        "--reverse",
    ])
    .args([
        "--encoding=UTF-8",
        "--no-color",
        "--format=%H%x1f%at%x1f%ae%x1f%an%x1f%s",
        "--fixed-strings",
        "--regexp-ignore-case",
    ])
    // A data do git aqui é a de commit, nunca anterior à de autoria: serve só para não ler o histórico todo.
    .arg(format!("--since=@{since}"))
    .args([
        format!("--author=<{my_email}>"),
        format!("--author={GITHUB_NOREPLY}>"),
    ]);
    let output = run(log)?;
    if !output.status.success() {
        return Err(stderr(&output));
    }

    let mut commits: Vec<_> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(5, '\x1f');
            let (hash, time) = (parts.next()?, parts.next()?.parse().ok()?);
            let (email, name, subject) = (parts.next()?, parts.next()?, parts.next()?);
            let mine =
                email.eq_ignore_ascii_case(my_email) || (email.ends_with(GITHUB_NOREPLY) && name == my_name);
            mine.then(|| Commit {
                hash: hash.into(),
                time,
                subject: subject.into(),
                github: None,
            })
        })
        .filter(|c| (since..until).contains(&c.time))
        .collect();
    if let Some(github) = github_repo(setting("remote.origin.url")).filter(|_| !commits.is_empty()) {
        let mut list = git(repo);
        list.args(["rev-list", "--exclude=refs/stash", "--all"])
            .arg(format!("--since=@{since}"))
            .args(["--not", "--remotes=origin"]);
        let output = run(list)?;
        if !output.status.success() {
            return Err(stderr(&output));
        }
        let unpushed = String::from_utf8_lossy(&output.stdout).into_owned();
        let unpushed: HashSet<_> = unpushed.lines().collect();
        for commit in &mut commits {
            commit.github = (!unpushed.contains(commit.hash.as_str())).then(|| github.clone());
        }
    }
    // Rebase e cherry-pick deixam cópias do mesmo commit em outras branches. Fica a que já foi enviada.
    commits.sort_by_key(|c| (c.time, c.github.is_none()));
    let mut seen = HashSet::new();
    commits.retain(|c| seen.insert((c.time, c.subject.clone())));
    Ok(commits)
}

/// `dono/nome` de um endereço https ou ssh do github.com. Descarta o usuário e a senha que vierem nele.
fn github_repo(remote: &str) -> Option<String> {
    let address = remote.split_once("://").map_or(remote, |(_, rest)| rest);
    let address = address.rsplit_once('@').map_or(address, |(_, rest)| rest);
    let path = address.strip_prefix("github.com")?.strip_prefix(['/', ':'])?;
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    is_github_repo(path).then(|| path.into())
}

fn is_github_repo(path: &str) -> bool {
    let valid = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    path.split_once('/')
        .is_some_and(|(owner, name)| valid(owner) && valid(name))
}

/// Abre o commit no navegador padrão.
pub fn open(repo: &str, hash: &str) -> Result<(), String> {
    if !is_github_repo(repo) || hash.len() < 40 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("O endereço do commit é inválido.".into());
    }
    gh(&["browse", hash, "-R", &format!("github.com/{repo}")]).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: &str = "eu@exemplo.com";
    const DAY: i64 = 1_765_411_200; // 11/12/2025 00:00 UTC

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tinker-journal-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn run_git(repo: &Path, args: &[&str], author: &str, authored: i64, committed: i64) {
        let output = git(repo)
            .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"])
            .args(args)
            .envs([("GIT_AUTHOR_NAME", "Eu"), ("GIT_COMMITTER_NAME", "Eu")])
            .envs([("GIT_AUTHOR_EMAIL", author), ("GIT_COMMITTER_EMAIL", author)])
            .env("GIT_AUTHOR_DATE", format!("@{authored} -0300"))
            .env("GIT_COMMITTER_DATE", format!("@{committed} -0300"))
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {}", stderr(&output));
    }

    fn commit(repo: &Path, message: &str, author: &str, time: i64) {
        run_git(
            repo,
            &["commit", "--allow-empty", "-qm", message],
            author,
            time,
            time,
        );
    }

    fn init(repo: &Path) {
        fs::create_dir_all(repo).unwrap();
        run_git(repo, &["init", "-qb", "main"], ME, 0, 0);
        run_git(repo, &["config", "user.email", ME], ME, 0, 0);
        run_git(repo, &["config", "user.name", "Eu"], ME, 0, 0);
    }

    fn subjects(repo: &Repo) -> Vec<&str> {
        repo.commits.iter().map(|c| c.subject.as_str()).collect()
    }

    #[test]
    fn reads_my_commits_of_the_period_from_every_branch() {
        let root = temp("periodo");
        let api = root.join("cliente/api");
        init(&api);
        commit(&api, "antes", ME, DAY - 1);
        commit(&api, "feat: início do dia é ção", ME, DAY);
        commit(&api, "de outra pessoa", "outra@exemplo.com", DAY + 10);
        commit(&api, "email parecido", "eu@exemplo.com.br", DAY + 11);
        commit(
            &api,
            "pelo site do GitHub",
            "1+eu@users.noreply.github.com",
            DAY + 20,
        );
        run_git(
            &api,
            &[
                "-c",
                "user.name=Outra",
                "commit",
                "--allow-empty",
                "-qm",
                "site, outra pessoa",
                "--author=Outra <2+outra@users.noreply.github.com>",
            ],
            ME,
            DAY + 21,
            DAY + 21,
        );
        run_git(&api, &["switch", "-qc", "ramo"], ME, 0, 0);
        commit(&api, "fix: no ramo", ME, DAY + 30);
        commit(&api, "amanhã", ME, DAY + 86_400);
        // Rebase feito no dia seguinte: vale a data de autoria, e a cópia não se repete.
        run_git(&api, &["switch", "-qc", "rebase", "main"], ME, 0, 0);
        run_git(
            &api,
            &["commit", "--allow-empty", "-qm", "fix: no ramo"],
            ME,
            DAY + 30,
            DAY + 90_000,
        );
        // O stash não é um commit do usuário.
        fs::write(api.join("a.txt"), "a").unwrap();
        run_git(&api, &["add", "."], ME, 0, 0);
        run_git(&api, &["stash"], ME, DAY + 40, DAY + 40);
        init(&root.join("vazio"));
        init(&root.join("api")); // sem commits no período
        commit(&root.join("api"), "antigo", ME, DAY - 500);

        let roots = [root];
        let journal = read(&roots, DAY, DAY + 86_400).unwrap();
        assert!(journal.warnings.is_empty(), "{:?}", journal.warnings);
        assert_eq!((journal.scanned, journal.repos.len()), (3, 1));
        assert_eq!(journal.repos[0].name, "api");
        assert_eq!(
            subjects(&journal.repos[0]),
            ["feat: início do dia é ção", "pelo site do GitHub", "fix: no ramo"]
        );
        assert_eq!(journal.repos[0].commits[0].time, DAY);
    }

    #[test]
    fn links_only_pushed_commits() {
        let root = temp("link");
        let (server, repo) = (root.join("servidor.git"), root.join("app"));
        init(&repo);
        run_git(&repo, &["init", "-q", "--bare", "../servidor.git"], ME, 0, 0);
        run_git(
            &repo,
            &["remote", "add", "origin", server.to_str().unwrap()],
            ME,
            0,
            0,
        );
        commit(&repo, "enviado", ME, DAY);
        run_git(&repo, &["push", "-q", "origin", "main"], ME, 0, 0);
        // Cópia local de um commit enviado: vale a enviada.
        run_git(&repo, &["switch", "-q", "--orphan", "copia"], ME, 0, 0);
        commit(&repo, "enviado", ME, DAY);
        commit(&repo, "só local", ME, DAY + 1);

        let url = "https://usuario:segredo@github.com/dono/app.git";
        run_git(&repo, &["config", "remote.origin.url", url], ME, 0, 0);
        let links = |roots: &[PathBuf]| -> Vec<_> {
            let journal = read(roots, DAY, DAY + 10).unwrap();
            let commits = journal.repos.into_iter().flat_map(|r| r.commits);
            commits.map(|c| (c.subject, c.github)).collect()
        };
        let roots = [repo.clone()];
        assert_eq!(
            links(&roots),
            [
                ("enviado".into(), Some("dono/app".into())),
                ("só local".into(), None)
            ]
        );
        run_git(&repo, &["remote", "remove", "origin"], ME, 0, 0);
        assert!(links(&roots).iter().all(|(_, github)| github.is_none()));
    }

    #[test]
    fn recognises_github_addresses() {
        for remote in [
            "https://github.com/dono/app.git",
            "https://token@github.com/dono/app/",
            "git@github.com:dono/app.git",
            "ssh://git@github.com/dono/app",
        ] {
            assert_eq!(github_repo(remote).as_deref(), Some("dono/app"), "{remote}");
        }
        for remote in [
            "",
            "https://gitlab.com/dono/app",
            "https://github.com.mau.com/a/b",
            "https://github.com/a/b/c",
            "C:/repos/app",
        ] {
            assert_eq!(github_repo(remote), None, "{remote}");
        }
        assert!(open("dono/app", "--help").is_err());
    }

    #[test]
    fn finds_repositories_without_configuration() {
        let root = temp("busca");
        for path in ["a/b/c/api", "projetos/Windows/app", "solto"] {
            init(&root.join(path));
            commit(&root.join(path), path, ME, DAY);
        }
        for path in [
            "node_modules/x",
            ".cache/x",
            "AppData/x",
            "Program Files/x",
            "$Recycle.Bin/x",
            "solto/dentro",
        ] {
            init(&root.join(path));
            commit(&root.join(path), path, ME, DAY);
        }
        let journal = read(&[root], DAY, DAY + 1).unwrap();
        let names: Vec<_> = journal.repos.iter().map(|r| r.name.as_str()).collect();
        assert_eq!((names, journal.warnings.len()), (vec!["api", "app", "solto"], 0));
    }

    #[test]
    fn searches_at_least_the_user_folder() {
        let home = std::env::home_dir().unwrap();
        assert!(roots(home.clone()).iter().any(|root| home.starts_with(root)));
    }

    #[test]
    fn worktrees_and_overlapping_folders_do_not_repeat_commits() {
        let root = temp("worktree");
        let repo = root.join("a");
        init(&repo);
        commit(&repo, "um", ME, DAY);
        run_git(&repo, &["worktree", "add", "-q", "../b"], ME, 0, 0);
        let roots = [root.clone(), repo];
        let journal = read(&roots, DAY, DAY + 1).unwrap();
        assert_eq!((journal.scanned, journal.repos.len()), (2, 1));
    }

    #[test]
    fn a_bad_repository_warns_and_does_not_hide_the_others() {
        let root = temp("avisos");
        init(&root.join("bom"));
        commit(&root.join("bom"), "um", ME, DAY);
        fs::create_dir_all(root.join("quebrado")).unwrap();
        fs::write(root.join("quebrado/.git"), "gitdir: /nao/existe").unwrap();
        let roots = [root];
        let journal = read(&roots, DAY, DAY + 1).unwrap();
        assert_eq!(journal.repos.len(), 1);
        assert_eq!(
            (journal.scanned, journal.warnings.len()),
            (2, 1),
            "{:?}",
            journal.warnings
        );
    }
}
