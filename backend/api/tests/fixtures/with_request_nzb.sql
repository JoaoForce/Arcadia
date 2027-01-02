UPDATE torrent_requests SET created_by_id = 100, edition_name = NULL, source = '{Blu-Ray}',
    container = '{MKV}', audio_bitrate_sampling = '{}', video_codec = '{h265}',
    video_resolution = '{1080p}', languages = '{Japanese}', subtitle_languages = '{Portuguese}'
WHERE id = 1;

INSERT INTO nzb_releases (id, title_group_id, uploaded_by_id, release_name, binary_sha256,
    semantic_sha256, nzb_payload_gz, total_size_bytes, file_count, segment_count, source,
    video_codec, resolution, audio_codecs, languages, subtitle_languages)
SELECT i, 1, 100, 'Demo', sha256(i::text::bytea), sha256(i::text::bytea), 'test', 10,
    1, 1, 'Blu-ray', 'HEVC', '1080p', '{FLAC}', '{JPN}', '{PT-BR}'
FROM generate_series(1, 7) i;
INSERT INTO nzb_release_files (nzb_release_id, position, poster, posted_at, subject, filename, segment_count, total_size_bytes)
SELECT id, 0, 'test', NOW(), 'Demo', 'demo.mkv', 1, 10 FROM nzb_releases;
UPDATE nzb_releases SET status = 'pending' WHERE id = 2;
UPDATE nzb_releases SET deleted_at = NOW() WHERE id = 3;
UPDATE nzb_releases SET resolution = '720p' WHERE id = 4;
UPDATE nzb_releases SET title_group_id = NULL WHERE id = 5;
UPDATE nzb_releases SET uploaded_by_id = 101 WHERE id IN (6,7);
UPDATE nzb_releases SET created_at = NOW() - INTERVAL '2 hours' WHERE id = 7;
