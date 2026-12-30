use std::mem::ManuallyDrop;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::time::Duration;
use windows::Win32::Media::Audio::{
    AUDIOCLIENT_ACTIVATION_PARAMS, AUDIOCLIENT_ACTIVATION_PARAMS_0,
    AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK, AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS,
    ActivateAudioInterfaceAsync, IActivateAudioInterfaceAsyncOperation,
    IActivateAudioInterfaceCompletionHandler, IActivateAudioInterfaceCompletionHandler_Impl,
    IAudioClient, PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
    VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
};
use windows::Win32::System::Com::BLOB;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Variant::VT_BLOB;
use windows::core::{Error, HRESULT, Interface, Ref, implement};
use yncorkit_video::Result;

const PATIENCE: Duration = Duration::from_secs(2);

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Ready(SyncSender<()>);

impl IActivateAudioInterfaceCompletionHandler_Impl for Ready_Impl {
    fn ActivateCompleted(&self, _: Ref<IActivateAudioInterfaceAsyncOperation>) -> Result<()> {
        let _ = self.0.try_send(());
        Ok(())
    }
}

pub fn client_of(process: u32) -> Result<IAudioClient> {
    let mut wish = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: process,
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    let mut value = ManuallyDrop::new(PROPVARIANT::default());
    unsafe {
        let content = &mut *value.Anonymous.Anonymous;
        content.vt = VT_BLOB;
        content.Anonymous.blob =
            BLOB { cbSize: size_of_val(&wish) as u32, pBlobData: (&raw mut wish).cast() };
    }
    let (sender, receiver) = sync_channel(1);
    let ready: IActivateAudioInterfaceCompletionHandler = Ready(sender).into();
    let (mut result, mut client) = (HRESULT(0), None);
    unsafe {
        let operation = ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&*value),
            &ready,
        )?;
        receiver.recv_timeout(PATIENCE).map_err(|_| Error::empty())?;
        operation.GetActivateResult(&mut result, &mut client)?;
    }
    result.ok()?;
    client.ok_or_else(Error::empty)?.cast()
}
