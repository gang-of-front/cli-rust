use super::*;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

#[test]
fn test_format_file_size_bytes() {
    assert_eq!(format_file_size(0), "0.00 B");
    assert_eq!(format_file_size(512), "512.00 B");
    assert_eq!(format_file_size(1023), "1023.00 B");
}

#[test]
fn test_format_file_size_kilobytes() {
    assert_eq!(format_file_size(1024), "1.00 KB");
    assert_eq!(format_file_size(1536), "1.50 KB");
    assert_eq!(format_file_size(2048), "2.00 KB");
    assert_eq!(format_file_size(10240), "10.00 KB");
}

#[test]
fn test_format_file_size_megabytes() {
    assert_eq!(format_file_size(1024 * 1024), "1.00 MB");
    assert_eq!(format_file_size(1024 * 1024 * 2), "2.00 MB");
    assert_eq!(format_file_size(1024 * 1024 * 512), "512.00 MB");
}

#[test]
fn test_format_file_size_gigabytes() {
    assert_eq!(format_file_size(1024_u64.pow(3)), "1.00 GB");
    assert_eq!(format_file_size(1024_u64.pow(3) * 2), "2.00 GB");
    assert_eq!(format_file_size(1024_u64.pow(3) * 10), "10.00 GB");
}

#[test]
fn test_format_file_size_edge_cases() {
    // Exatamente no limite entre unidades
    assert_eq!(format_file_size(1023), "1023.00 B");
    assert_eq!(format_file_size(1024), "1.00 KB");
    assert_eq!(format_file_size(1024 * 1024 - 1), "1024.00 KB");
    assert_eq!(format_file_size(1024 * 1024), "1.00 MB");
}

#[test]
fn test_list_files_empty_directory() {
    let temp_dir = TempDir::new().unwrap();
    let files = list_files(temp_dir.path()).unwrap();
    assert_eq!(files.len(), 0);
}

#[test]
fn test_list_files_single_file() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test.txt");
    fs::write(&file_path, "test content").unwrap();

    let files = list_files(temp_dir.path()).unwrap();
    assert_eq!(files.len(), 1);
    assert!(files.contains(&file_path));
}

#[test]
fn test_list_files_multiple_files() {
    let temp_dir = TempDir::new().unwrap();
    let file1 = temp_dir.path().join("file1.txt");
    let file2 = temp_dir.path().join("file2.txt");
    let file3 = temp_dir.path().join("file3.txt");

    fs::write(&file1, "content1").unwrap();
    fs::write(&file2, "content2").unwrap();
    fs::write(&file3, "content3").unwrap();

    let files = list_files(temp_dir.path()).unwrap();
    assert_eq!(files.len(), 3);
    assert!(files.contains(&file1));
    assert!(files.contains(&file2));
    assert!(files.contains(&file3));
}

#[test]
fn test_list_files_nested_directories() {
    let temp_dir = TempDir::new().unwrap();
    let subdir = temp_dir.path().join("subdir");
    fs::create_dir(&subdir).unwrap();

    let file1 = temp_dir.path().join("file1.txt");
    let file2 = subdir.join("file2.txt");
    let file3 = subdir.join("file3.txt");

    fs::write(&file1, "content1").unwrap();
    fs::write(&file2, "content2").unwrap();
    fs::write(&file3, "content3").unwrap();

    let files = list_files(temp_dir.path()).unwrap();
    assert_eq!(files.len(), 3);
    assert!(files.contains(&file1));
    assert!(files.contains(&file2));
    assert!(files.contains(&file3));
}

#[test]
fn test_list_files_deeply_nested() {
    let temp_dir = TempDir::new().unwrap();
    let level1 = temp_dir.path().join("level1");
    let level2 = level1.join("level2");
    let level3 = level2.join("level3");

    fs::create_dir_all(&level3).unwrap();

    let file1 = temp_dir.path().join("root.txt");
    let file2 = level1.join("level1.txt");
    let file3 = level2.join("level2.txt");
    let file4 = level3.join("level3.txt");

    fs::write(&file1, "root").unwrap();
    fs::write(&file2, "level1").unwrap();
    fs::write(&file3, "level2").unwrap();
    fs::write(&file4, "level3").unwrap();

    let files = list_files(temp_dir.path()).unwrap();
    assert_eq!(files.len(), 4);
    assert!(files.contains(&file1));
    assert!(files.contains(&file2));
    assert!(files.contains(&file3));
    assert!(files.contains(&file4));
}

#[test]
fn test_list_files_nonexistent_directory() {
    let nonexistent_path = PathBuf::from("/nonexistent/path/that/does/not/exist");
    let result = list_files(&nonexistent_path);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Diretório não existe"));
}

#[test]
fn test_list_files_file_instead_of_directory() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test.txt");
    fs::write(&file_path, "test").unwrap();

    let result = list_files(&file_path);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Caminho não é um diretório"));
}

#[test]
fn test_list_files_mixed_structure() {
    let temp_dir = TempDir::new().unwrap();
    let subdir1 = temp_dir.path().join("subdir1");
    let subdir2 = temp_dir.path().join("subdir2");
    fs::create_dir(&subdir1).unwrap();
    fs::create_dir(&subdir2).unwrap();

    let file1 = temp_dir.path().join("root1.txt");
    let file2 = temp_dir.path().join("root2.txt");
    let file3 = subdir1.join("sub1.txt");
    let file4 = subdir2.join("sub2.txt");
    let file5 = subdir2.join("sub3.txt");

    fs::write(&file1, "root1").unwrap();
    fs::write(&file2, "root2").unwrap();
    fs::write(&file3, "sub1").unwrap();
    fs::write(&file4, "sub2").unwrap();
    fs::write(&file5, "sub3").unwrap();

    let files = list_files(temp_dir.path()).unwrap();
    assert_eq!(files.len(), 5);
    assert!(files.contains(&file1));
    assert!(files.contains(&file2));
    assert!(files.contains(&file3));
    assert!(files.contains(&file4));
    assert!(files.contains(&file5));
}

