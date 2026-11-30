from worker.text_chunker import chunk_vietnamese_text


def test_preserves_words_and_splits_long_text():
    text = (
        "TP. Hồ Chí Minh là trung tâm kinh tế lớn nhất cả nước với dân số khoảng 9.5 triệu người. "
        "Nhiều dự án công nghệ trí tuệ nhân tạo, xử lý ngôn ngữ tự nhiên và tổng hợp tiếng nói "
        "đang được phát triển mạnh mẽ bởi các kỹ sư Việt Nam nhằm phục vụ cộng đồng.\n\n"
        "Đoạn văn thứ hai khá dài, gồm nhiều mệnh đề nối tiếp nhau bởi dấu phẩy, dấu chấm phẩy; "
        "mục đích là kiểm tra thuật toán tách đoạn có giữ nguyên toàn bộ từ ngữ tiếng Việt có dấu "
        "như ă, â, đ, ê, ô, ơ, ư mà không vượt quá giới hạn ký tự cho phép của mô hình AI hay không!"
    )
    chunks = chunk_vietnamese_text(text, target_chars=120, max_chars=160)
    assert len(chunks) >= 3
    for chunk in chunks:
        assert len(chunk.text) <= 160
        assert chunk.text.strip() != ""

    # All words preserved
    reconstructed = " ".join(c.text for c in chunks)
    assert "TP. Hồ Chí Minh" in reconstructed
    assert "9.5 triệu" in reconstructed
    assert "ă, â, đ, ê, ô, ơ, ư" in reconstructed

    # Paragraph flags preserved
    assert any(c.is_paragraph_end for c in chunks[:-1])
    assert chunks[-1].is_paragraph_end is True


def test_empty_input():
    assert chunk_vietnamese_text("   \n\n  ") == []
