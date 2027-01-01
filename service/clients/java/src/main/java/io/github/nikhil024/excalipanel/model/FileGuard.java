// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What holds for a file. */
public final class FileGuard extends Thing {
    public List<JsonNode> memories() {
        return readList("memories", JsonNode.class);
    }

    public FileGuard memories(List<JsonNode> value) {
        put("memories", value);
        return this;
    }

    /** The objects that it belongs to. */
    public List<JsonNode> objects() {
        return readList("objects", JsonNode.class);
    }

    public FileGuard objects(List<JsonNode> value) {
        put("objects", value);
        return this;
    }

    public List<JsonNode> others() {
        return readList("others", JsonNode.class);
    }

    public FileGuard others(List<JsonNode> value) {
        put("others", value);
        return this;
    }

    public List<String> owners() {
        return readList("owners", String.class);
    }

    public FileGuard owners(List<String> value) {
        put("owners", value);
        return this;
    }

    public String path() {
        return read("path", String.class);
    }

    public FileGuard path(String value) {
        put("path", value);
        return this;
    }

    public String repository() {
        return read("repository", String.class);
    }

    public FileGuard repository(String value) {
        put("repository", value);
        return this;
    }

    /** The rules for the file and for what it belongs to, by their ids. Those about code can be checked where the file is. */
    public JsonNode rules() {
        return node("rules");
    }

    public FileGuard rules(JsonNode value) {
        put("rules", value);
        return this;
    }
}
