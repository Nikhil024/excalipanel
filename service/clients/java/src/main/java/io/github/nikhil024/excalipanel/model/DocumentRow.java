// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A document without its text. */
public final class DocumentRow extends Thing {
    /** The files that are attached to it, by their ids. */
    public Map<String, Attachment> attachments() {
        return readMap("attachments", Attachment.class);
    }

    public DocumentRow attachments(Map<String, Attachment> value) {
        put("attachments", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public DocumentRow created(Long value) {
        put("created", value);
        return this;
    }

    public List<String> decisions() {
        return readList("decisions", String.class);
    }

    public DocumentRow decisions(List<String> value) {
        put("decisions", value);
        return this;
    }

    public List<String> diagrams() {
        return readList("diagrams", String.class);
    }

    public DocumentRow diagrams(List<String> value) {
        put("diagrams", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public DocumentRow id(String value) {
        put("id", value);
        return this;
    }

    public List<String> objects() {
        return readList("objects", String.class);
    }

    public DocumentRow objects(List<String> value) {
        put("objects", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public DocumentRow tags(List<String> value) {
        put("tags", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public DocumentRow title(String value) {
        put("title", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public DocumentRow updated(Long value) {
        put("updated", value);
        return this;
    }
}
