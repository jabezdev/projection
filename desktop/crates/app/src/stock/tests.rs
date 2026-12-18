use super::parse::*;
use super::providers::*;
use super::*;

#[test]
fn openverse_photos_parse_with_license_and_paging() {
    let body = r#"{
        "page_count": 3,
        "results": [
            {
                "id": "ov-1",
                "title": "Golden sunrise over hills",
                "creator": "Hannah",
                "license": "cc0",
                "width": 1920,
                "height": 1080,
                "thumbnail": "https://thumb.example/1.jpg",
                "url": "https://img.example/1.png",
                "filetype": "png"
            },
            {
                "id": "ov-bad",
                "title": "Insecure link",
                "url": "http://img.example/insecure.jpg"
            }
        ]
    }"#;
    let parsed = parse_openverse(body, 1).unwrap();
    assert!(parsed.has_more);
    assert_eq!(parsed.items.len(), 1);
    assert_eq!(parsed.items[0].title, "Golden sunrise over hills");
    assert_eq!(parsed.items[0].license, "CC0");
    assert_eq!(parsed.items[0].extension, "png");
}

#[test]
fn pexels_videos_prefer_1080p_mp4_over_4k_streams() {
    let body = r#"{
        "next_page": "https://api.pexels.com/videos/search?page=2",
        "videos": [
            {
                "id": 42,
                "duration": 18,
                "image": "https://images.pexels.com/thumb.jpg",
                "user": { "name": "David" },
                "video_files": [
                    { "file_type": "video/mp4", "width": 3840, "height": 2160, "link": "https://videos.pexels.com/4k.mp4" },
                    { "file_type": "video/mp4", "width": 1920, "height": 1080, "link": "https://videos.pexels.com/1080p.mp4" },
                    { "file_type": "video/mp4", "width": 1280, "height": 720, "link": "https://videos.pexels.com/720p.mp4" }
                ]
            }
        ]
    }"#;
    let parsed = parse_pexels_videos(body).unwrap();
    assert!(parsed.has_more);
    assert_eq!(parsed.items.len(), 1);
    assert_eq!(parsed.items[0].download_url, "https://videos.pexels.com/1080p.mp4");
    assert_eq!((parsed.items[0].width, parsed.items[0].height, parsed.items[0].duration_secs), (1920, 1080, Some(18)));
}

#[test]
fn pixabay_photos_and_videos_parse_and_cap_video_width() {
    let photos = r#"{
        "totalHits": 10,
        "hits": [{
            "id": 9,
            "tags": "clouds, sky, worship",
            "user": "Miriam",
            "imageWidth": 1920,
            "imageHeight": 1280,
            "webformatURL": "https://pixabay.com/small.jpg",
            "largeImageURL": "https://pixabay.com/large.jpg"
        }]
    }"#;
    let parsed = parse_pixabay_photos(photos, 1).unwrap();
    assert!(!parsed.has_more);
    assert_eq!(parsed.items[0].title, "clouds, sky, worship");

    let videos = r#"{
        "totalHits": 50,
        "hits": [{
            "id": 11,
            "tags": "light rays",
            "user": "Paul",
            "duration": 25,
            "videos": {
                "large": { "url": "https://cdn.pixabay.com/4k.mp4", "width": 3840, "height": 2160, "thumbnail": "https://cdn.pixabay.com/t.jpg" },
                "medium": { "url": "https://cdn.pixabay.com/hd.mp4", "width": 1920, "height": 1080, "thumbnail": "https://cdn.pixabay.com/t.jpg" }
            }
        }]
    }"#;
    let parsed = parse_pixabay_videos(videos, 1).unwrap();
    assert!(parsed.has_more);
    assert_eq!(parsed.items[0].download_url, "https://cdn.pixabay.com/hd.mp4");
}

#[test]
fn download_urls_must_be_https_and_filenames_are_sanitized() {
    assert!(valid_https_url("https://example.com/a.jpg").is_ok());
    assert!(valid_https_url("http://example.com/a.jpg").is_err());
    assert!(valid_https_url("file:///etc/passwd").is_err());
    assert_eq!(safe_stem("../Sunset: 2026 / Grace!", "12"), "Sunset 2026 Grace");
    assert_eq!(safe_stem("!!!", "12"), "stock-12");
    assert_eq!(safe_extension("exe", StockKind::Image), "jpg");
    assert_eq!(safe_extension("png", StockKind::Image), "png");
    assert_eq!(safe_extension("mov", StockKind::Video), "mp4");
    assert_eq!(
        encode_query("https://api.example/s", &[("q", "light & grace"), ("page", "2")]),
        "https://api.example/s?q=light%20%26%20grace&page=2"
    );
}
