// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** One of the two. A version is what it's compared with, and a text is what would take its place. */
public final class Against extends Thing {
    /** Another text of it. */
    public String text() {
        return read("text", String.class);
    }

    public Against text(String value) {
        put("text", value);
        return this;
    }

    /** The id of a version of the landscape in which it was another one. */
    public String version() {
        return read("version", String.class);
    }

    public Against version(String value) {
        put("version", value);
        return this;
    }
}
