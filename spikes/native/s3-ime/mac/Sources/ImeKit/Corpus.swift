import Foundation

public enum VietCorpus {
    public static let sentence = "Tiếng Việt có dấu, người ở được"

    public static let words: [String] = [
        "Tiếng", "Việt", "có", "dấu", "người", "ở", "được", "toán", "việt", "nam", "xin", "chào", "các", "bạn",
        "hôm", "nay", "trời", "đẹp", "quá", "chúng", "tôi", "đang", "làm", "việc", "với", "máy", "tính", "thử",
        "nghiệm", "gõ", "tiếng", "không", "mất", "chữ", "lặp", "ký", "tự", "thành", "phố", "Hồ", "Chí", "Minh",
        "nước", "mắm", "phở", "bánh", "mì", "cà", "phê", "sữa", "đá", "yêu", "thương", "quê", "hương", "đất",
        "nước", "trường", "học", "giáo", "viên", "sinh", "khuyến", "khích", "huyền", "thoại", "hoà", "bình",
        "khoẻ", "mạnh", "quyết", "định", "chuyển", "động", "luật", "pháp", "quản", "lý", "công", "nghệ", "thông",
        "tin", "phần", "mềm", "ứng", "dụng", "lập", "trình", "dữ", "liệu", "bảo", "mật", "hệ", "thống", "kết",
        "nối", "mạng", "xã", "hội", "văn", "hoá", "lịch", "sử", "đường", "phố", "ngõ", "hẻm", "buổi", "sáng",
        "chiều", "tối", "đêm", "khuya", "ngủ", "ngon", "mơ", "đẹp", "hạnh", "phúc", "gia", "đình", "bạn", "bè",
        "cảm", "ơn", "xin", "lỗi", "tạm", "biệt", "hẹn", "gặp", "lại", "ngày", "mai", "tuần", "tháng", "năm",
        "thế", "giới", "vũ", "trụ", "quỹ", "đạo", "hành", "tinh", "mặt", "trời", "ánh", "sáng", "bóng", "tối",
        "chuột", "bàn", "phím", "màn", "hình", "cửa", "sổ", "tập", "tin", "thư", "mục", "sao", "chép", "dán",
        "tìm", "kiếm", "thay", "thế", "lưu", "trữ", "mở", "đóng", "xoá", "sửa", "đổi", "nhanh", "chậm", "mượt",
        "giật", "lag", "ổn", "định", "hiệu", "năng", "tối", "ưu", "kiểm", "tra", "báo", "cáo", "kết", "quả",
    ]

    public static func words200() -> [String] { Array(words.prefix(200)) }
}
