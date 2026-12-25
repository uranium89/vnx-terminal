"""i18n table integrity tests."""

from vnx import i18n


def test_all_keys_present_in_both_languages():
    assert set(i18n.STRINGS["vi"].keys()) == set(i18n.STRINGS["en"].keys())
    assert i18n.STRINGS["vi"], "vi table must not be empty"


def test_t_and_fallback():
    i18n.set_lang("en")
    assert i18n.t("col_last") == "Last"
    i18n.set_lang("vi")
    assert i18n.t("col_last") == "Giá cuối"
    assert i18n.t("status_open", time="10:00") == "Phiên đang mở · cập nhật 10:00"
    assert i18n.t("nonexistent_key") == "nonexistent_key"
    i18n.set_lang("zz")
    assert i18n.t("col_last") == "Giá cuối"
