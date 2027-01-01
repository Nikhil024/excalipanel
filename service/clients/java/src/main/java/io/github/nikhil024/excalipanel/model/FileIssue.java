// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something about a part of a file. */
public final class FileIssue extends Thing {
    /** Which file it's in, if several were sent. */
    public String file() {
        return read("file", String.class);
    }

    public FileIssue file(String value) {
        put("file", value);
        return this;
    }

    /** Counted from 1, if it's known. */
    public Long line() {
        return read("line", Long.class);
    }

    public FileIssue line(Long value) {
        put("line", value);
        return this;
    }

    public String message() {
        return read("message", String.class);
    }

    public FileIssue message(String value) {
        put("message", value);
        return this;
    }

    /** Such as `objects[3].parent`. Empty if it's about all of the file. */
    public String path() {
        return read("path", String.class);
    }

    public FileIssue path(String value) {
        put("path", value);
        return this;
    }
}
