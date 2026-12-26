//! GitLab fetchers. All classify as `Safety::Network`: the `host` option decides where the auth
//! token (`GITLAB_TOKEN`) goes, and `client::rest_get` sends it to whatever host that names. The
//! host is only checked for shape, so an untrusted local dashboard must not get to pick it.
//! Otherwise mirrors the `github_*` family contract; differences from GitHub are documented in
//! [`client`] and [`common`].
//!
//! Auth: `GITLAB_TOKEN` env var (Personal Access Token with `read_api` scope is enough for the
//! shipped fetchers). Missing auth surfaces as a placeholder payload, not a panic.

use std::sync::Arc;

pub(crate) mod client;
pub(crate) mod common;
pub(crate) mod items;
mod my_mrs;
mod pipeline_status;
mod repo_issues;
mod repo_mrs;
mod repo_stars;
mod review_requests;

use super::Fetcher;

pub fn fetchers() -> Vec<Arc<dyn Fetcher>> {
    vec![
        Arc::new(my_mrs::GitlabMyMrs),
        Arc::new(review_requests::GitlabReviewRequests),
        Arc::new(repo_mrs::GitlabRepoMrs),
        Arc::new(repo_issues::GitlabRepoIssues),
        Arc::new(repo_stars::GitlabRepoStars),
        Arc::new(pipeline_status::GitlabPipelineStatus),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fetcher::Safety;

    #[test]
    fn every_fetcher_needs_trust_because_config_picks_the_token_host() {
        for fetcher in fetchers() {
            assert_eq!(fetcher.safety(), Safety::Network, "{}", fetcher.name());
        }
    }
}
