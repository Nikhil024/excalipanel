// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewDocument extends Thing {
    public List<String> decisions() {
        return readList("decisions", String.class);
    }

    public NewDocument decisions(List<String> value) {
        put("decisions", value);
        return this;
    }

    public List<String> diagrams() {
        return readList("diagrams", String.class);
    }

    public NewDocument diagrams(List<String> value) {
        put("diagrams", value);
        return this;
    }

    /** Made by the server if there's none. */
    public String id() {
        return read("id", String.class);
    }

    public NewDocument id(String value) {
        put("id", value);
        return this;
    }

    public List<String> objects() {
        return readList("objects", String.class);
    }

    public NewDocument objects(List<String> value) {
        put("objects", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public NewDocument tags(List<String> value) {
        put("tags", value);
        return this;
    }

    /** Markdown, 256 kB at most. `[Shop](record:object/x)` names an object, a diagram, a decision, a document, a contract or a channel. */
    public String text() {
        return read("text", String.class);
    }

    public NewDocument text(String value) {
        put("text", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public NewDocument title(String value) {
        put("title", value);
        return this;
    }
}
