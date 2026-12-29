// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** It starts as a draft. */
public final class NewDecision extends Thing {
    /** Without it it's what the key is called. */
    public String author() {
        return read("author", String.class);
    }

    public NewDecision author(String value) {
        put("author", value);
        return this;
    }

    /** Markdown, and so are the next two. */
    public String context() {
        return read("context", String.class);
    }

    public NewDecision context(String value) {
        put("context", value);
        return this;
    }

    /** The day it was made, as in 2026-12-29. Without it it's today. */
    public String date() {
        return read("date", String.class);
    }

    public NewDecision date(String value) {
        put("date", value);
        return this;
    }

    public String decision() {
        return read("decision", String.class);
    }

    public NewDecision decision(String value) {
        put("decision", value);
        return this;
    }

    /** Earlier decisions. */
    public List<String> decisions() {
        return readList("decisions", String.class);
    }

    public NewDecision decisions(List<String> value) {
        put("decisions", value);
        return this;
    }

    public List<String> diagrams() {
        return readList("diagrams", String.class);
    }

    public NewDecision diagrams(List<String> value) {
        put("diagrams", value);
        return this;
    }

    /** Proposals. */
    public List<String> drafts() {
        return readList("drafts", String.class);
    }

    public NewDecision drafts(List<String> value) {
        put("drafts", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewDecision id(String value) {
        put("id", value);
        return this;
    }

    public List<Link> links() {
        return readList("links", Link.class);
    }

    public NewDecision links(List<Link> value) {
        put("links", value);
        return this;
    }

    public String notes() {
        return read("notes", String.class);
    }

    public NewDecision notes(String value) {
        put("notes", value);
        return this;
    }

    public List<String> objects() {
        return readList("objects", String.class);
    }

    public NewDecision objects(List<String> value) {
        put("objects", value);
        return this;
    }

    public String summary() {
        return read("summary", String.class);
    }

    public NewDecision summary(String value) {
        put("summary", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public NewDecision title(String value) {
        put("title", value);
        return this;
    }
}
