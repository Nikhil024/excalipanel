// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Decision extends Thing {
    public String author() {
        return read("author", String.class);
    }

    public Decision author(String value) {
        put("author", value);
        return this;
    }

    /** Markdown, and so are the next two. */
    public String context() {
        return read("context", String.class);
    }

    public Decision context(String value) {
        put("context", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Decision created(Long value) {
        put("created", value);
        return this;
    }

    /** The day it was made, as in 2026-12-29. */
    public String date() {
        return read("date", String.class);
    }

    public Decision date(String value) {
        put("date", value);
        return this;
    }

    public String decision() {
        return read("decision", String.class);
    }

    public Decision decision(String value) {
        put("decision", value);
        return this;
    }

    public List<String> decisions() {
        return readList("decisions", String.class);
    }

    public Decision decisions(List<String> value) {
        put("decisions", value);
        return this;
    }

    public List<String> diagrams() {
        return readList("diagrams", String.class);
    }

    public Decision diagrams(List<String> value) {
        put("diagrams", value);
        return this;
    }

    public List<String> drafts() {
        return readList("drafts", String.class);
    }

    public Decision drafts(List<String> value) {
        put("drafts", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Decision id(String value) {
        put("id", value);
        return this;
    }

    public List<Link> links() {
        return readList("links", Link.class);
    }

    public Decision links(List<Link> value) {
        put("links", value);
        return this;
    }

    public String notes() {
        return read("notes", String.class);
    }

    public Decision notes(String value) {
        put("notes", value);
        return this;
    }

    /** What people call it by, counted from 1. */
    public Long number() {
        return read("number", Long.class);
    }

    public Decision number(Long value) {
        put("number", value);
        return this;
    }

    public List<String> objects() {
        return readList("objects", String.class);
    }

    public Decision objects(List<String> value) {
        put("objects", value);
        return this;
    }

    public DecisionStatus status() {
        return read("status", DecisionStatus.class);
    }

    public Decision status(DecisionStatus value) {
        put("status", value);
        return this;
    }

    public String summary() {
        return read("summary", String.class);
    }

    public Decision summary(String value) {
        put("summary", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public Decision title(String value) {
        put("title", value);
        return this;
    }

    /** Every status it had, the first one first. */
    public List<Transition> transitions() {
        return readList("transitions", Transition.class);
    }

    public Decision transitions(List<Transition> value) {
        put("transitions", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Decision updated(Long value) {
        put("updated", value);
        return this;
    }
}
