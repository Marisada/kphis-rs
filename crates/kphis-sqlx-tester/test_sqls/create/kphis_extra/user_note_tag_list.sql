CREATE TABLE `kphis_extra`.`user_note_tag_list` (
	`user_note_tag_list_id` INT(11) UNSIGNED NOT NULL AUTO_INCREMENT,
    `user_note_id` INT(11) UNSIGNED NOT NULL,
    `user_note_tag_id` INT(11) UNSIGNED NOT NULL,
	`create_user` VARCHAR(250) COLLATE 'tis620_thai_ci' NOT NULL,
	`create_datetime` DATETIME NOT NULL,
	`update_user` VARCHAR(250) COLLATE 'tis620_thai_ci' NOT NULL,
	`update_datetime` DATETIME NOT NULL,
	`version` INT(11) NOT NULL,
	PRIMARY KEY (`user_note_tag_list_id`) USING BTREE,
	UNIQUE INDEX `user_note_id_tag_id` (`user_note_id`,`user_note_tag_id`) USING BTREE,
    INDEX `user_note_tag_id` (`user_note_tag_id`) USING BTREE,
    INDEX `user_note_id` (`user_note_id`) USING BTREE
) ENGINE=InnoDB CHARACTER SET=utf8mb4 COLLATE=utf8mb4_general_ci ROW_FORMAT=DYNAMIC;