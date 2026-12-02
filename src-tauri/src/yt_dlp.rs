use tauri::Manager;
use yt_dlp::Downloader;
use yt_dlp::client::deps::Libraries;
use std::path::PathBuf;

#[tauri::command]
pub async fn download_video(app_handle: tauri::AppHandle) -> String{
    
    let video_url= "https://music.youtube.com/watch?v=JWxoRY7AFSw";

    let libraries = Libraries::new(
        PathBuf::from(app_handle.path().app_data_dir().unwrap().join("bin")),
        PathBuf::from(app_handle.path().app_data_dir().unwrap().join("bin"))
    );

    let downloader = Downloader::builder(libraries, PathBuf::from(app_handle.path().app_cache_dir().unwrap()))
        .build()
        .await;
    
    let video = downloader.as_ref().expect("").fetch_video_infos(video_url).await.unwrap();

    let video_path = downloader.as_ref().expect("").download_audio_stream_with_quality(&video, "test.mp3" , yt_dlp::model::AudioQuality::Best, yt_dlp::model::AudioCodecPreference::MP3)
        .await;

    return video_path.unwrap().into_string().expect("");
}