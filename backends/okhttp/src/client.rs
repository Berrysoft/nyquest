use std::sync::Arc;

use jni::refs::Global;
use nyquest_interface::{
    client::{CachingBehavior, ClientOptions, ProxyOptions},
    Error, Result,
};

use crate::jvm::{vm_exec, JniResult};

jni::bind_java_type! {
    JOkHttpClient => okhttp3.OkHttpClient,
}

jni::bind_java_type! {
    JOkHttpClientBuilder => "okhttp3.OkHttpClient$Builder",
    type_map {
        JOkHttpClient => okhttp3.OkHttpClient,
        JProxy => java.net.Proxy,
        JDuration => java.time.Duration,
    },
    constructors {
        fn new(),
    },
    methods {
        fn build() -> JOkHttpClient,

        fn proxy(proxy: JProxy),
        fn follow_redirects(follow: jboolean),
        fn follow_ssl_redirects(follow: jboolean),
        fn call_timeout(timeout: JDuration),
    }
}

jni::bind_java_type! {
    JProxy => java.net.Proxy,
    fields {
        #[allow(non_snake_case)]
        static NO_PROXY: JProxy,
    }
}

jni::bind_java_type! {
    JDuration => java.time.Duration,
    methods {
        static fn of_millis(millis: jlong) -> JDuration,
    }
}

jni::bind_java_type! {
    JCacheControl => okhttp3.CacheControl,
}

jni::bind_java_type! {
    JCacheControlBuilder => "okhttp3.CacheControl$Builder",
    type_map {
        JCacheControl => okhttp3.CacheControl,
    },
    constructors {
        fn new(),
    },
}

#[derive(Debug, Clone)]
pub struct OkHttpClient {
    client: Arc<Global<JOkHttpClient<'static>>>,
    pub base_url: Option<String>,
    pub user_agent: Option<String>,
    pub default_headers: Vec<(String, String)>,
    pub caching_behavior: CachingBehavior,
}

impl OkHttpClient {
    pub fn new(options: ClientOptions) -> Result<Self> {
        if options.ignore_certificate_errors {
            return Err(Error::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "ignore certificate errors is not supported by the OkHttp backend",
            )));
        }

        let client = vm_exec(|env| {
            let builder = JOkHttpClientBuilder::new(env)?;
            match options.proxy_options {
                ProxyOptions::Default => {}
                ProxyOptions::None => {
                    let no_proxy = JProxy::NO_PROXY(env)?;
                    builder.proxy(env, no_proxy)?;
                }
                ProxyOptions::Custom { .. } => todo!(),
            }
            if options.use_cookies {
                todo!();
            }
            builder.follow_redirects(env, options.follow_redirects)?;
            builder.follow_ssl_redirects(env, options.follow_redirects)?;
            if let Some(timeout) = options.request_timeout {
                let timeout = JDuration::of_millis(env, timeout.as_millis() as i64)?;
                builder.call_timeout(env, timeout)?;
            }
            let client = builder.build(env)?;
            env.new_global_ref(client)
        })
        .map_err(std::io::Error::other)?;
        Ok(Self {
            client: Arc::new(client),
            base_url: options.base_url,
            user_agent: options.user_agent,
            default_headers: options.default_headers,
            caching_behavior: options.caching_behavior,
        })
    }
}
