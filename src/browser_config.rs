use crate::fetcher::FetchError;
use std::env;
use std::path::PathBuf;
use std::time::Duration;

/// Configuration for headless browser automation
#[derive(Clone, Debug)]
pub struct BrowserConfig {
    /// Run browser in headless mode (no GUI)
    pub headless: bool,

    /// Browser window size (width, height)
    pub window_size: (u32, u32),

    /// User agent string
    pub user_agent: String,

    /// Optional path to Chrome/Chromium binary
    pub chrome_path: Option<PathBuf>,

    /// Additional Chrome command-line arguments
    pub chrome_args: Vec<String>,

    /// Timeout for page loading
    pub page_load_timeout: Duration,

    /// Wait for network to be idle before considering page loaded
    pub wait_for_network_idle: bool,

    /// Timeout for network idle wait
    pub network_idle_timeout: Duration,

    /// Additional delay after page load for JS frameworks to hydrate
    pub post_load_delay: Duration,

    /// Disable loading images for faster crawling
    pub disable_images: bool,

    /// Disable loading CSS for faster crawling
    pub disable_css: bool,

    /// Disable JavaScript (defeats purpose of browser mode!)
    pub disable_javascript: bool,

    /// Disable loading fonts
    pub disable_fonts: bool,

    /// Maximum memory usage in MB before cleanup
    pub max_memory_mb: u64,

    /// Maximum pages to crawl before restarting browser
    pub max_pages_before_restart: usize,

    /// Enable comprehensive stealth mode
    pub enable_stealth_mode: bool,

    /// Custom stealth scripts to inject (advanced users)
    pub custom_stealth_scripts: Vec<String>,

    /// Randomize viewport size to avoid fingerprinting
    pub randomize_viewport: bool,

    /// Target viewport sizes (min, max) for randomization
    pub viewport_range: ((u32, u32), (u32, u32)),
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            headless: true,
            window_size: (1920, 1080),
            user_agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string(),
            chrome_path: None,
            chrome_args: default_chrome_args(),
            page_load_timeout: Duration::from_secs(30),
            wait_for_network_idle: true,
            network_idle_timeout: Duration::from_secs(2),
            post_load_delay: Duration::from_millis(500),
            disable_images: false,
            disable_css: false,
            disable_javascript: false,
            disable_fonts: false,
            max_memory_mb: 2048,
            max_pages_before_restart: 1000,
            enable_stealth_mode: true,  // Enable by default
            custom_stealth_scripts: Vec::new(),
            randomize_viewport: false,
            viewport_range: ((1366, 768), (1920, 1080)),
        }
    }
}

/// Default Chrome command-line arguments for headless automation
pub fn default_chrome_args() -> Vec<String> {
    vec![
        "--disable-dev-shm-usage".to_string(),                     // Docker compatibility
        "--no-sandbox".to_string(),                                // Docker compatibility
        "--disable-gpu".to_string(),                               // Headless GPU
        "--disable-blink-features=AutomationControlled".to_string(), // Anti-detection
        "--disable-extensions".to_string(),                        // Disable extensions
        "--disable-background-networking".to_string(),             // Faster startup
        "--disable-background-timer-throttling".to_string(),       // Prevent JS throttling
        "--disable-backgrounding-occluded-windows".to_string(),   // Prevent tab throttling
        "--disable-breakpad".to_string(),                          // Disable crash reporter
        "--disable-component-extensions-with-background-pages".to_string(),
        "--disable-features=TranslateUI,BlinkGenPropertyTrees".to_string(),
        "--disable-ipc-flooding-protection".to_string(),
        "--disable-renderer-backgrounding".to_string(),
        "--enable-features=NetworkService,NetworkServiceInProcess".to_string(),
        "--force-color-profile=srgb".to_string(),
        "--hide-scrollbars".to_string(),
        "--metrics-recording-only".to_string(),
        "--mute-audio".to_string(),
        // Additional stealth-specific arguments
        "--disable-features=IsolateOrigins,site-per-process".to_string(),
        "--disable-site-isolation-trials".to_string(),
        "--disable-features=ImprovedCookieControls".to_string(),
        "--disable-features=LazyFrameLoading".to_string(),
        "--disable-features=GlobalMediaControls".to_string(),
        "--disable-default-apps".to_string(),
        "--no-first-run".to_string(),
        "--no-service-autorun".to_string(),
        "--password-store=basic".to_string(),
        "--use-mock-keychain".to_string(),
        "--disable-component-update".to_string(),
        "--exclude-switches=enable-automation".to_string(),
        "--disable-infobars".to_string(),
    ]
}

/// Generate comprehensive stealth JavaScript injection scripts
pub fn generate_stealth_scripts() -> Vec<String> {
    vec![
        // Script 1: Remove webdriver detection (multiple methods for robustness)
        r#"
        // Method 1: Direct delete and redefine
        delete Object.getPrototypeOf(navigator).webdriver;

        // Method 2: Override on navigator object
        Object.defineProperty(navigator, 'webdriver', {
            get: () => undefined,
            configurable: true
        });

        // Method 3: Override on Navigator prototype
        Object.defineProperty(Object.getPrototypeOf(navigator), 'webdriver', {
            get: () => undefined,
            configurable: true
        });
        "#.to_string(),

        // Script 2: Add chrome object
        r#"
        window.chrome = {
            app: {
                isInstalled: false,
            },
            webstore: {
                onInstallStageChanged: {},
                onDownloadProgress: {},
            },
            runtime: {
                PlatformOs: {
                    MAC: 'mac',
                    WIN: 'win',
                    ANDROID: 'android',
                    CROS: 'cros',
                    LINUX: 'linux',
                    OPENBSD: 'openbsd',
                },
                PlatformArch: {
                    ARM: 'arm',
                    X86_32: 'x86-32',
                    X86_64: 'x86-64',
                },
                PlatformNaclArch: {
                    ARM: 'arm',
                    X86_32: 'x86-32',
                    X86_64: 'x86-64',
                },
                RequestUpdateCheckStatus: {
                    THROTTLED: 'throttled',
                    NO_UPDATE: 'no_update',
                    UPDATE_AVAILABLE: 'update_available',
                },
                OnInstalledReason: {
                    INSTALL: 'install',
                    UPDATE: 'update',
                    CHROME_UPDATE: 'chrome_update',
                    SHARED_MODULE_UPDATE: 'shared_module_update',
                },
                OnRestartRequiredReason: {
                    APP_UPDATE: 'app_update',
                    OS_UPDATE: 'os_update',
                    PERIODIC: 'periodic',
                },
            },
        };
        "#.to_string(),

        // Script 3: Override permissions API
        r#"
        const originalQuery = window.navigator.permissions.query;
        window.navigator.permissions.query = (parameters) => (
            parameters.name === 'notifications' ?
                Promise.resolve({ state: Notification.permission }) :
                originalQuery(parameters)
        );
        "#.to_string(),

        // Script 4: Mock plugins
        r#"
        Object.defineProperty(navigator, 'plugins', {
            get: () => [
                {
                    0: {type: "application/x-google-chrome-pdf", suffixes: "pdf", description: "Portable Document Format", enabledPlugin: Plugin},
                    description: "Portable Document Format",
                    filename: "internal-pdf-viewer",
                    length: 1,
                    name: "Chrome PDF Plugin"
                },
                {
                    0: {type: "application/pdf", suffixes: "pdf", description: "", enabledPlugin: Plugin},
                    description: "",
                    filename: "mhjfbmdgcfjbbpaeojofohoefgiehjai",
                    length: 1,
                    name: "Chrome PDF Viewer"
                },
                {
                    0: {type: "application/x-nacl", suffixes: "", description: "Native Client Executable", enabledPlugin: Plugin},
                    1: {type: "application/x-pnacl", suffixes: "", description: "Portable Native Client Executable", enabledPlugin: Plugin},
                    description: "",
                    filename: "internal-nacl-plugin",
                    length: 2,
                    name: "Native Client"
                }
            ],
        });
        "#.to_string(),

        // Script 5: Mock languages
        r#"
        Object.defineProperty(navigator, 'languages', {
            get: () => ['en-US', 'en'],
        });
        "#.to_string(),

        // Script 6: Override toString for detection bypass
        r#"
        const originalToString = Function.prototype.toString;
        Function.prototype.toString = function() {
            if (this === window.navigator.permissions.query) {
                return 'function query() { [native code] }';
            }
            return originalToString.call(this);
        };
        "#.to_string(),

        // Script 7: Mock battery API
        r#"
        Object.defineProperty(navigator, 'getBattery', {
            get: () => () => Promise.resolve({
                charging: true,
                chargingTime: 0,
                dischargingTime: Infinity,
                level: 1.0,
                addEventListener: () => {},
                removeEventListener: () => {},
                dispatchEvent: () => true,
            }),
        });
        "#.to_string(),

        // Script 8: Mock connection
        r#"
        Object.defineProperty(navigator, 'connection', {
            get: () => ({
                effectiveType: '4g',
                rtt: 100,
                downlink: 10,
                saveData: false,
            }),
        });
        "#.to_string(),

        // Script 9: Mock screen depth
        r#"
        Object.defineProperty(screen, 'colorDepth', {
            get: () => 24,
        });
        Object.defineProperty(screen, 'pixelDepth', {
            get: () => 24,
        });
        "#.to_string(),

        // Script 10: Override Notification permission
        r#"
        const originalNotification = window.Notification;
        Object.defineProperty(Notification, 'permission', {
            get: () => 'default',
        });
        "#.to_string(),
    ]
}

/// Find Chrome or Chromium binary on the system
pub fn find_chrome_binary(config: &BrowserConfig) -> Result<PathBuf, FetchError> {
    // 1. Check config override
    if let Some(ref path) = config.chrome_path {
        if path.exists() {
            return Ok(path.clone());
        } else {
            return Err(FetchError::Browser(format!(
                "Chrome binary not found at configured path: {:?}",
                path
            )));
        }
    }

    // 2. Check environment variable
    if let Ok(path_str) = env::var("CHROME_PATH") {
        let path = PathBuf::from(path_str);
        if path.exists() {
            return Ok(path);
        }
    }

    // 3. Platform-specific default locations
    #[cfg(target_os = "macos")]
    let default_paths = vec![
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/Applications/Google Chrome Canary.app/Contents/MacOS/Google Chrome Canary",
    ];

    #[cfg(target_os = "linux")]
    let default_paths = vec![
        "/usr/bin/google-chrome",
        "/usr/bin/google-chrome-stable",
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
        "/snap/bin/chromium",
    ];

    #[cfg(target_os = "windows")]
    let default_paths = vec![
        "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
        "C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe",
        "C:\\Program Files\\Chromium\\Application\\chrome.exe",
    ];

    // Check default paths
    for path_str in default_paths {
        let path = PathBuf::from(path_str);
        if path.exists() {
            return Ok(path);
        }
    }

    // Chrome not found
    Err(FetchError::BrowserNotFound)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = BrowserConfig::default();
        assert!(config.headless);
        assert_eq!(config.window_size, (1920, 1080));
        assert!(config.wait_for_network_idle);
    }

    #[test]
    fn test_chrome_args() {
        let args = default_chrome_args();
        assert!(args.contains(&"--disable-gpu".to_string()));
        assert!(args.contains(&"--no-sandbox".to_string()));
    }

    #[test]
    fn test_find_chrome_binary() {
        let config = BrowserConfig::default();
        // This test will pass if Chrome is installed
        let result = find_chrome_binary(&config);
        // On CI, this might fail, so we just test that it returns something
        match result {
            Ok(path) => {
                assert!(path.exists(), "Chrome binary should exist at: {:?}", path);
            }
            Err(FetchError::BrowserNotFound) => {
                // This is acceptable if Chrome isn't installed
                println!("Chrome not found (expected in CI or minimal environments)");
            }
            Err(e) => panic!("Unexpected error: {}", e),
        }
    }
}
