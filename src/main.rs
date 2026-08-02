// Tushare 中转站可用性验证工具 —— Rust(axum) 后端 + wry WebView 内嵌 Vue 前端
// 双击 exe → 弹出原生 GUI 窗口 → 窗口内嵌 WebView 渲染 Vue 页面（不打开浏览器）
#![windows_subsystem = "windows"]

use axum::{
    extract::Json,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;
use wry::{
    application::{
        dpi::LogicalSize,
        event::{Event, WindowEvent},
        event_loop::{ControlFlow, EventLoop},
        window::WindowBuilder,
    },
    webview::{WebContext, WebViewBuilder},
};

const ICON_PNG: &[u8] = include_bytes!("app.png");

const PORT: u16 = 18888;

#[derive(Deserialize)]
struct VerifyRequest {
    url: String,
    token: String,
}

#[derive(Serialize)]
struct VerifyResponse {
    success: bool,
    status_text: String,
    body: String,
}

const INDEX_HTML: &str = include_str!("index.html");

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn verify(Json(req): Json<VerifyRequest>) -> impl IntoResponse {
    let resp = do_verify(&req.url, &req.token).await;
    Json(resp)
}

async fn do_verify(url: &str, token: &str) -> VerifyResponse {
    let payload = serde_json::json!({
        "api_name": "daily",
        "params": { "limit": "10" },
        "token": token
    });

    let client = reqwest::Client::new();

    match client
        .post(url)
        .json(&payload)
        .timeout(Duration::from_secs(15))
        .send()
        .await
    {
        Ok(resp) => {
            let status = resp.status();
            let body = match resp.text().await {
                Ok(t) => t,
                Err(_) => String::new(),
            };

            if !status.is_success() {
                return VerifyResponse {
                    success: false,
                    status_text: format!("验证失败 — 服务器返回 HTTP {}", status),
                    body,
                };
            }

            match serde_json::from_str::<serde_json::Value>(&body) {
                Ok(parsed) => {
                    let formatted =
                        serde_json::to_string_pretty(&parsed).unwrap_or_else(|_| body.clone());
                    if let Some(code) = parsed.get("code") {
                        let code_str = code.to_string().trim_matches('"').to_string();
                        if code_str != "0" {
                            let msg = parsed
                                .get("msg")
                                .and_then(|v| v.as_str())
                                .unwrap_or("未知错误")
                                .to_string();
                            return VerifyResponse {
                                success: false,
                                status_text: format!(
                                    "验证失败 — 接口返回错误 (code={}): {}",
                                    code_str, msg
                                ),
                                body: formatted,
                            };
                        }
                    }
                    VerifyResponse {
                        success: true,
                        status_text: "验证成功 ✓ 数据已返回".to_string(),
                        body: formatted,
                    }
                }
                Err(_) => {
                    if body.trim().is_empty() {
                        VerifyResponse {
                            success: false,
                            status_text: "验证失败 — 返回内容为空".to_string(),
                            body: String::new(),
                        }
                    } else {
                        VerifyResponse {
                            success: true,
                            status_text: "验证成功 ✓".to_string(),
                            body,
                        }
                    }
                }
            }
        }
        Err(e) => VerifyResponse {
            success: false,
            status_text: format!("验证失败 — 无法连接服务器: {}", e),
            body: String::new(),
        },
    }
}

// 在本进程内启动 axum 服务（跑在独立线程 + 独立 tokio runtime 上）
fn start_server() {
    std::thread::spawn(|| {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        rt.block_on(async {
            let app = Router::new()
                .route("/", get(index))
                .route("/api/verify", post(verify));
            let addr = SocketAddr::from(([127, 0, 0, 1], PORT));
            let listener = tokio::net::TcpListener::bind(addr)
                .await
                .expect("bind 127.0.0.1:18888 失败（端口可能被占用）");
            axum::serve(listener, app)
                .await
                .expect("axum serve 失败");
        });
    });
}

// 等待后端端口就绪（最多约 5 秒）
fn wait_for_server() {
    for _ in 0..100 {
        if std::net::TcpStream::connect(("127.0.0.1", PORT)).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn main() {
    start_server();
    wait_for_server();

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Tushare中转站可用性验证 闲鱼店铺:tushare量化数据站")
        .with_inner_size(LogicalSize::new(880.0, 780.0))
        .build(&event_loop)
        .expect("window");

    // 设置窗口图标（标题栏 + 任务栏）
    if let Ok(img) = image::load_from_memory(ICON_PNG) {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        if let Ok(icon) =
            wry::application::window::Icon::from_rgba(rgba.into_raw(), w, h)
        {
            let _ = window.set_window_icon(Some(icon));
        }
    }

    // WebView2 用户数据目录：默认会在 exe 同目录生成 "<exe>.WebView2" 文件夹。
    // 这里重定向到 %LOCALAPPDATA%\TushareValidator，保持 exe 目录干净。
    let data_dir = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("TushareValidator");
    let _ = std::fs::create_dir_all(&data_dir);
    let mut web_context = WebContext::new(Some(data_dir));

    let _webview = WebViewBuilder::new(window)
        .expect("webview builder")
        .with_url(&format!("http://127.0.0.1:{}/", PORT))
        .expect("webview url")
        .with_web_context(&mut web_context)
        .build()
        .expect("webview build");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event, .. } => {
                match event {
                    WindowEvent::CloseRequested => {
                        *control_flow = ControlFlow::Exit;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    });
}
