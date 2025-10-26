use tonic::{transport::Server, Request, Response, Status};
use tokio_stream::wrappers::ReceiverStream;

mod fileset;

pub mod hello {
    tonic::include_proto!("hello");
}

// import traitu i serwera
use hello::files_manager_server::{FilesManager, FilesManagerServer};
use hello::{FileRequest, FileResponse};
use hello::{ReadFilesRequest, ReadResponseFiles};


#[derive(Default)]
pub struct FilesStore {}

#[tonic::async_trait]
impl FilesManager for FilesStore {

    async fn send_file(
        &self,
        request: Request<FileRequest>,
    ) -> Result<Response<FileResponse>, Status> {
        println!("Got a request: {:?}", request);
        let name = request.into_inner().name;
        let reply = FileResponse {
            status: true,
            uuid: "12-31-4".to_string(),
        };

        Ok(Response::new(reply))
    }

    async fn read_files(
        &self,
        request: Request<ReadFilesRequest>,
    ) -> Result<Response<ReadResponseFiles>, Status> {
        println!("Got a request: {:?}", request);
        let name = request.into_inner().uuid;
        let reply = ReadResponseFiles {
            name: vec![name]
        };

        Ok(Response::new(reply))
    }
}

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::]:50051".parse()?;
    let file_ser = FilesStore::default();
    println!("Server listening on {}", addr);

    Server::builder()
        .add_service(FilesManagerServer::new(file_ser))
        .serve(addr)
        .await?;

    Ok(())
}