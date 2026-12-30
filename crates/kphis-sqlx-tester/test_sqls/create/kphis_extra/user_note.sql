CREATE TABLE `kphis_extra`.`user_note` (
	`user_note_id` INT(11) UNSIGNED NOT NULL AUTO_INCREMENT,
	`user_note_detail` TEXT DEFAULT NULL,
	`loginname` VARCHAR(250) COLLATE 'tis620_thai_ci' NOT NULL,
    `shared` VARCHAR(1) DEFAULT NULL,
	`create_user` VARCHAR(250) COLLATE 'tis620_thai_ci' NOT NULL,
	`create_datetime` DATETIME NOT NULL,
	`update_user` VARCHAR(250) COLLATE 'tis620_thai_ci' NOT NULL,
	`update_datetime` DATETIME NOT NULL,
	`version` INT(11) NOT NULL,
	PRIMARY KEY (`user_note_id`) USING BTREE,
    INDEX `loginname` (`loginname`) USING BTREE
) ENGINE=InnoDB CHARACTER SET=utf8mb4 COLLATE=utf8mb4_general_ci ROW_FORMAT=DYNAMIC;