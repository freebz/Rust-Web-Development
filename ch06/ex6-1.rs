// 코드 6-1 로그 수준

use log::{info, warn, error, debug}

info!("User {} logged in", user.id);
warn!("User {} logged in {} times", user.id, login_count);
err!("Failed to load User {} from DB", user.id);
debug!(
    "User {} access controls: {}, {}",
    user.id, user.admin, user.supervisor
);