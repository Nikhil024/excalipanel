// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A page of its own, about any number of things. */
public final class Document extends Thing {
    /** By the id of the file, which is where its contents are. */
    public Map<String, Attachment> attachments() {
        return readMap("attachments", Attachment.class);
    }

    public Document attachments(Map<String, Attachment> value) {
        put("attachments", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Document created(Long value) {
        put("created", value);
        return this;
    }

    public List<String> decisions() {
        return readList("decisions", String.class);
    }

    public Document decisions(List<String> value) {
        put("decisions", value);
        return this;
    }

    public List<String> diagrams() {
        return readList("diagrams", String.class);
    }

    public Document diagrams(List<String> value) {
        put("diagrams", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Document id(String value) {
        put("id", value);
        return this;
    }

    public List<String> objects() {
        return readList("objects", String.class);
    }

    public Document objects(List<String> value) {
        put("objects", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public Document tags(List<String> value) {
        put("tags", value);
        return this;
    }

    /** Markdown. */
    public String text() {
        return read("text", String.class);
    }

    public Document text(String value) {
        put("text", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public Document title(String value) {
        put("title", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Document updated(Long value) {
        put("updated", value);
        return this;
    }
}
