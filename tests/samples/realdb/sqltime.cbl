       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLTIME.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 WS-ID      PIC 9(3)     VALUE 0.
       01 WS-FROM    PIC X(8)     VALUE "00:00:07".
       01 WS-TO      PIC X(8)     VALUE SPACES.
       PROCEDURE DIVISION.
           EXEC SQL CREATE TABLE T (ID INTEGER, S TIME, E TIME)
           END-EXEC.
           EXEC SQL INSERT INTO T VALUES (1, '09:05:00',
               '23:59:59') END-EXEC.
           EXEC SQL INSERT INTO T VALUES (2, :WS-FROM,
               '12:00:00') END-EXEC.
           DISPLAY SQLCODE.
           MOVE 1 TO WS-ID.
           EXEC SQL SELECT S, E INTO :WS-FROM, :WS-TO
               FROM T WHERE ID = :WS-ID END-EXEC.
           DISPLAY WS-FROM " " WS-TO " " SQLCODE.
           MOVE "09:00:00" TO WS-TO.
           EXEC SQL SELECT ID INTO :WS-ID FROM T
               WHERE S < :WS-TO END-EXEC.
           DISPLAY WS-ID " " SQLCODE.
           STOP RUN.
