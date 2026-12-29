// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class ConnectionTold extends Thing {
    /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
    public JsonNode before() {
        return node("before");
    }

    public ConnectionTold before(JsonNode value) {
        put("before", value);
        return this;
    }

    /** The id of who did it, a person or a key. Null if the server did it by itself. */
    public String by() {
        return read("by", String.class);
    }

    public ConnectionTold by(String value) {
        put("by", value);
        return this;
    }

    /** Of the record that it's about. */
    public String id() {
        return read("id", String.class);
    }

    public ConnectionTold id(String value) {
        put("id", value);
        return this;
    }

    public String landscape() {
        return read("landscape", String.class);
    }

    public ConnectionTold landscape(String value) {
        put("landscape", value);
        return this;
    }

    public String organization() {
        return read("organization", String.class);
    }

    public ConnectionTold organization(String value) {
        put("organization", value);
        return this;
    }

    /** As it is after it. If it was deleted, as it was before. */
    public Connection record_() {
        return read("record", Connection.class);
    }

    public ConnectionTold record_(Connection value) {
        put("record", value);
        return this;
    }

    /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public ConnectionTold revision(Long value) {
        put("revision", value);
        return this;
    }

    /** The record is too large to be sent. Ask for it. */
    public Boolean tooLarge() {
        return read("tooLarge", Boolean.class);
    }

    public ConnectionTold tooLarge(Boolean value) {
        put("tooLarge", value);
        return this;
    }
}
