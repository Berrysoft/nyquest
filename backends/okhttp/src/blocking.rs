use std::io::Read;

use nyquest_interface::{
    blocking::{BlockingBackend, BlockingClient, BlockingResponse, Request},
    client::ClientOptions,
    Result,
};

use crate::{client::OkHttpClient, response::OkHttpResponse, OkHttpBackend};

impl BlockingBackend for OkHttpBackend {
    type BlockingClient = OkHttpClient;

    fn create_blocking_client(&self, options: ClientOptions) -> Result<Self::BlockingClient> {
        OkHttpClient::new(options)
    }
}

impl BlockingClient for OkHttpClient {
    type Response = OkHttpResponse;

    fn request(&self, req: Request) -> Result<Self::Response> {
        todo!()
    }
}

impl BlockingResponse for OkHttpResponse {
    fn status(&self) -> u16 {
        todo!()
    }

    fn content_length(&self) -> Option<u64> {
        todo!()
    }

    fn get_header(&self, header: &str) -> Result<Vec<String>> {
        todo!()
    }

    fn text(&mut self) -> Result<String> {
        todo!()
    }

    fn bytes(&mut self) -> Result<Vec<u8>> {
        todo!()
    }
}

impl Read for OkHttpResponse {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        todo!()
    }
}
