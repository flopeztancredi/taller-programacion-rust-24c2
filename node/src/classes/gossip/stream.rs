use std::sync::mpsc::{self, Receiver, RecvError, SendError, Sender};

/// Worker Stream
///
/// Esta estructura modela un canal bidireccional por el cual se va a estar comunicando el 'worker' de tipo SEND,
/// con su 'manager'[ GossipSendManager ] o con el nodo [ Node ] en el caso de que se quiera pasar algun mensaje
/// de algun cliente.
#[derive(Debug)]
pub struct WorkerStream {
    sender: Sender<Vec<u8>>,
    receiver: Receiver<Vec<u8>>,
}
impl WorkerStream {
    /// Constructor de la estructura, devuelve un par de canales
    pub fn new() -> (Self, Self) {
        let (request_sender, request_receiver): (Sender<Vec<u8>>, Receiver<Vec<u8>>) =
            mpsc::channel();
        let (response_sender, response_receiver): (Sender<Vec<u8>>, Receiver<Vec<u8>>) =
            mpsc::channel();
        (
            WorkerStream {
                sender: request_sender,
                receiver: response_receiver,
            },
            WorkerStream {
                sender: response_sender,
                receiver: request_receiver,
            },
        )
    }

    /// Lee un mensaje del canal
    pub fn read(&self) -> Result<Vec<u8>, RecvError> {
        self.receiver.recv()
    }

    /// Escribe un mensaje en el canal
    pub fn write(&self, t: Vec<u8>) -> Result<(), SendError<Vec<u8>>> {
        self.sender.send(t)
    }
}
