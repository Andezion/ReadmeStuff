use serde::Deserialize;
use std::time::Duration;

const DEFAULT_BASE_URL: &str = "https://leetcode.com";

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Badge {
    pub id: String,
    pub display_name: String,
    pub icon: String,
    pub creation_date: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgesResponse {
    pub badges_count: u32,
    pub badges: Vec<Badge>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Language {
    #[serde(rename = "languageName")]
    pub name: String,
    #[serde(rename = "problemsSolved")]
    pub solved_amount: u32,
}

#[derive(Debug, Deserialize)]
pub struct Solved {
    #[serde(rename = "solvedProblem")]
    pub solved_problem: u32,
    #[serde(rename = "easySolved")]
    pub easy_solved: u32,
    #[serde(rename = "mediumSolved")]
    pub medium_solved: u32,
    #[serde(rename = "hardSolved")]
    pub hard_solved: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Skill {
    #[serde(rename = "tagName")]
    pub name: String,
    #[serde(rename = "problemsSolved")]
    pub amount: u32,
}

#[derive(Debug, Deserialize)]
pub struct SkillsResponse {
    pub advanced: Vec<Skill>,
    pub intermediate: Vec<Skill>,
    pub fundamental: Vec<Skill>,
}

#[derive(Debug)]
pub struct LeetcodeProfile {
    pub solved: Solved,
    pub languages: Vec<Language>,
    pub skills: SkillsResponse,
    pub badges: BadgesResponse,
}

const PROFILE_QUERY: &str = r#"query userProfile($username: String!) {
  matchedUser(username: $username) {
    submitStats { acSubmissionNum { difficulty count } }
    languageProblemCount { languageName problemsSolved }
    tagProblemCounts {
      advanced { tagName problemsSolved }
      intermediate { tagName problemsSolved }
      fundamental { tagName problemsSolved }
    }
    badges { id displayName icon creationDate }
  }
}"#;

#[derive(Debug, Deserialize)]
struct GqlResponse {
    data: Option<GqlData>,
    #[serde(default)]
    errors: Vec<GqlError>,
}

#[derive(Debug, Deserialize)]
struct GqlError {
    message: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GqlData {
    matched_user: Option<GqlUser>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GqlUser {
    submit_stats: GqlSubmitStats,
    language_problem_count: Vec<Language>,
    tag_problem_counts: SkillsResponse,
    badges: Vec<Badge>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GqlSubmitStats {
    ac_submission_num: Vec<GqlDifficultyCount>,
}

#[derive(Debug, Deserialize)]
struct GqlDifficultyCount {
    difficulty: String,
    count: u32,
}

const MAX_ATTEMPTS: u32 = 3;

pub struct LeetcodeApi {
    base_url: String,
    client: reqwest::blocking::Client,
}

impl LeetcodeApi {
    pub fn new(base_url: impl Into<String>) -> Self {
        LeetcodeApi {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            client: reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(20))
                .user_agent("Mozilla/5.0 (compatible; readme-stuff/1.0)")
                .build()
                .expect("failed to build HTTP client"),
        }
    }

    pub fn profile(&self, username: &str) -> Result<LeetcodeProfile> {
        let mut last_err = String::new();
        for attempt in 1..=MAX_ATTEMPTS {
            match self.query_profile(username) {
                Ok(p) => return Ok(p),
                Err(QueryError::Fatal(e)) => return Err(e.into()),
                Err(QueryError::Transient(e)) => {
                    last_err = e;
                    if attempt < MAX_ATTEMPTS {
                        std::thread::sleep(Duration::from_secs(2 * attempt as u64));
                    }
                }
            }
        }
        Err(format!("leetcode: giving up after {MAX_ATTEMPTS} attempts: {last_err}").into())
    }

    fn query_profile(&self, username: &str) -> std::result::Result<LeetcodeProfile, QueryError> {
        let url = format!("{}/graphql", self.base_url);
        let body = serde_json::json!({
            "query": PROFILE_QUERY,
            "variables": { "username": username },
        });
        let resp = self
            .client
            .post(&url)
            .header("Referer", format!("{}/{}/", self.base_url, username))
            .json(&body)
            .send()
            .map_err(|e| QueryError::Transient(e.to_string()))?;

        let status = resp.status();
        let text = resp
            .text()
            .map_err(|e| QueryError::Transient(e.to_string()))?;
        if !status.is_success() {
            return Err(QueryError::Transient(format!(
                "HTTP {status}: {}",
                snippet(&text)
            )));
        }
        let parsed: GqlResponse = serde_json::from_str(&text).map_err(|e| {
            QueryError::Transient(format!("invalid JSON ({e}): {}", snippet(&text)))
        })?;
        if !parsed.errors.is_empty() {
            let msgs: Vec<_> = parsed.errors.into_iter().map(|e| e.message).collect();
            return Err(QueryError::Fatal(format!("leetcode: {}", msgs.join("; "))));
        }
        let user = parsed
            .data
            .and_then(|d| d.matched_user)
            .ok_or_else(|| QueryError::Fatal(format!("leetcode: user '{username}' not found")))?;
        Ok(user.into_profile(&self.base_url))
    }

    pub fn amount_of_solved_problems(&self, username: &str) -> Result<Solved> {
        Ok(self.profile(username)?.solved)
    }

    pub fn badges(&self, username: &str) -> Result<BadgesResponse> {
        Ok(self.profile(username)?.badges)
    }

    pub fn languages(&self, username: &str) -> Result<Vec<Language>> {
        Ok(self.profile(username)?.languages)
    }

    pub fn skills(&self, username: &str) -> Result<SkillsResponse> {
        Ok(self.profile(username)?.skills)
    }
}

enum QueryError {
    Transient(String),
    Fatal(String),
}

fn snippet(text: &str) -> String {
    let t: String = text.trim().chars().take(160).collect();
    if t.is_empty() {
        "<empty body>".into()
    } else {
        t
    }
}

impl GqlUser {
    fn into_profile(self, base_url: &str) -> LeetcodeProfile {
        let count = |d: &str| {
            self.submit_stats
                .ac_submission_num
                .iter()
                .find(|c| c.difficulty.eq_ignore_ascii_case(d))
                .map(|c| c.count)
                .unwrap_or(0)
        };
        let solved = Solved {
            solved_problem: count("All"),
            easy_solved: count("Easy"),
            medium_solved: count("Medium"),
            hard_solved: count("Hard"),
        };
        let badges: Vec<Badge> = self
            .badges
            .into_iter()
            .map(|mut b| {
                if b.icon.starts_with('/') {
                    b.icon = format!("{base_url}{}", b.icon);
                }
                b
            })
            .collect();
        LeetcodeProfile {
            solved,
            languages: self.language_problem_count,
            skills: self.tag_problem_counts,
            badges: BadgesResponse {
                badges_count: badges.len() as u32,
                badges,
            },
        }
    }
}

impl Default for LeetcodeApi {
    fn default() -> Self {
        Self::new(DEFAULT_BASE_URL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"data":{"matchedUser":{
        "submitStats":{"acSubmissionNum":[
            {"difficulty":"All","count":10},{"difficulty":"Easy","count":5},
            {"difficulty":"Medium","count":4},{"difficulty":"Hard","count":1}]},
        "languageProblemCount":[{"languageName":"Rust","problemsSolved":7}],
        "tagProblemCounts":{
            "advanced":[{"tagName":"Trie","problemsSolved":2}],
            "intermediate":[],
            "fundamental":[{"tagName":"Array","problemsSolved":9}]},
        "badges":[
            {"id":"1","displayName":"A","icon":"https://x/a.png","creationDate":"2025-01-01"},
            {"id":"2","displayName":"B","icon":"/static/b.png","creationDate":"2025-02-01"}]
    }}}"#;

    #[test]
    fn parses_graphql_profile() {
        let parsed: GqlResponse = serde_json::from_str(SAMPLE).unwrap();
        let p = parsed
            .data
            .unwrap()
            .matched_user
            .unwrap()
            .into_profile("https://leetcode.com");
        assert_eq!(p.solved.solved_problem, 10);
        assert_eq!(p.solved.easy_solved, 5);
        assert_eq!(p.solved.medium_solved, 4);
        assert_eq!(p.solved.hard_solved, 1);
        assert_eq!(p.languages[0].name, "Rust");
        assert_eq!(p.skills.advanced[0].amount, 2);
        assert_eq!(p.badges.badges_count, 2);
        assert_eq!(p.badges.badges[1].icon, "https://leetcode.com/static/b.png");
    }

    #[test]
    fn missing_user_is_none() {
        let parsed: GqlResponse = serde_json::from_str(
            r#"{"data":{"matchedUser":null},"errors":[{"message":"That user does not exist."}]}"#,
        )
        .unwrap();
        assert!(parsed.data.unwrap().matched_user.is_none());
        assert_eq!(parsed.errors.len(), 1);
    }

    #[test]
    fn test_leetcode_live() -> Result<()> {
        let p = LeetcodeApi::default().profile("Andezion")?;
        println!("Solved: {:?}", p.solved);
        println!("Languages: {:?}", p.languages);
        println!("Skills (advanced): {:?}", p.skills.advanced);
        println!("Badges: {}", p.badges.badges_count);
        assert!(p.solved.solved_problem > 0);
        Ok(())
    }
}
