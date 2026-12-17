// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
// XAU AI PRO Core - Referencias do servidor WS.
// Estrutura pequena para nao estourar aridade nos handlers.

use std::sync::Arc;

use super::state::WsSharedState;
use crate::mt5session::Mt5SessionManager;
use crate::risk::RiskEngine;

/// Referencias compartilhadas das rotas WS.
pub struct ServerRefs {
    pub shared: Arc<WsSharedState>,
    pub mt5: Arc<Mt5SessionManager>,
    pub risk: Arc<RiskEngine>,
}
