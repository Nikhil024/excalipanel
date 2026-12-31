// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Where something is in the code. */
public final class CodePlace extends Thing {
    /** Only if it's another one than that of the repository. */
    public String branch() {
        return read("branch", String.class);
    }

    public CodePlace branch(String value) {
        put("branch", value);
        return this;
    }

    /** Counted from 1. */
    public Long line() {
        return read("line", Long.class);
    }

    public CodePlace line(Long value) {
        put("line", value);
        return this;
    }

    /** A folder or a file, from the top of the repository on and with `/`. Empty for all of it. */
    public String path() {
        return read("path", String.class);
    }

    public CodePlace path(String value) {
        put("path", value);
        return this;
    }

    /** One of the repositories of the landscape, by its id. */
    public String repository() {
        return read("repository", String.class);
    }

    public CodePlace repository(String value) {
        put("repository", value);
        return this;
    }
}
