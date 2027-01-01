// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class DocumentFields extends Thing {
    public List<String> decisions() {
        return readList("decisions", String.class);
    }

    public DocumentFields decisions(List<String> value) {
        put("decisions", value);
        return this;
    }

    public List<String> diagrams() {
        return readList("diagrams", String.class);
    }

    public DocumentFields diagrams(List<String> value) {
        put("diagrams", value);
        return this;
    }

    public List<String> objects() {
        return readList("objects", String.class);
    }

    public DocumentFields objects(List<String> value) {
        put("objects", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public DocumentFields tags(List<String> value) {
        put("tags", value);
        return this;
    }

    public String text() {
        return read("text", String.class);
    }

    public DocumentFields text(String value) {
        put("text", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public DocumentFields title(String value) {
        put("title", value);
        return this;
    }
}
