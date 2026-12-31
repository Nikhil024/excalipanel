// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** The same, or one that a newer version of the app made. That's kept and not checked. */
public final class AnyRuleCheck extends Thing {
    public String kind() {
        return read("kind", String.class);
    }

    public AnyRuleCheck kind(String value) {
        put("kind", value);
        return this;
    }

    public String like() {
        return read("like", String.class);
    }

    public AnyRuleCheck like(String value) {
        put("like", value);
        return this;
    }

    public Boolean not() {
        return read("not", Boolean.class);
    }

    public AnyRuleCheck not(Boolean value) {
        put("not", value);
        return this;
    }

    public WhichObjects of() {
        return read("of", WhichObjects.class);
    }

    public AnyRuleCheck of(WhichObjects value) {
        put("of", value);
        return this;
    }

    public WhichObjects from() {
        return read("from", WhichObjects.class);
    }

    public AnyRuleCheck from(WhichObjects value) {
        put("from", value);
        return this;
    }

    public Boolean only() {
        return read("only", Boolean.class);
    }

    public AnyRuleCheck only(Boolean value) {
        put("only", value);
        return this;
    }

    /** Only connections of these kinds. All of them if there are none. */
    public List<Relation> relations() {
        return readList("relations", Relation.class);
    }

    public AnyRuleCheck relations(List<Relation> value) {
        put("relations", value);
        return this;
    }

    public WhichObjects to() {
        return read("to", WhichObjects.class);
    }

    public AnyRuleCheck to(WhichObjects value) {
        put("to", value);
        return this;
    }

    public Long most() {
        return read("most", Long.class);
    }

    public AnyRuleCheck most(Long value) {
        put("most", value);
        return this;
    }

    public List<LineNeed> needs() {
        return readList("needs", LineNeed.class);
    }

    public AnyRuleCheck needs(List<LineNeed> value) {
        put("needs", value);
        return this;
    }

    public String group() {
        return read("group", String.class);
    }

    public AnyRuleCheck group(String value) {
        put("group", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public AnyRuleCheck tags(List<String> value) {
        put("tags", value);
        return this;
    }

    public List<Ring> rings() {
        return readList("rings", Ring.class);
    }

    public AnyRuleCheck rings(List<Ring> value) {
        put("rings", value);
        return this;
    }

    public List<String> technologies() {
        return readList("technologies", String.class);
    }

    public AnyRuleCheck technologies(List<String> value) {
        put("technologies", value);
        return this;
    }

    public WhatIsCounted what() {
        return read("what", WhatIsCounted.class);
    }

    public AnyRuleCheck what(WhatIsCounted value) {
        put("what", value);
        return this;
    }

    /** Is in each of them. */
    public String always() {
        return read("always", String.class);
    }

    public AnyRuleCheck always(String value) {
        put("always", value);
        return this;
    }

    public String files() {
        return read("files", String.class);
    }

    public AnyRuleCheck files(String value) {
        put("files", value);
        return this;
    }

    /** Is in none of them. */
    public String never() {
        return read("never", String.class);
    }

    public AnyRuleCheck never(String value) {
        put("never", value);
        return this;
    }

    public List<String> modules() {
        return readList("modules", String.class);
    }

    public AnyRuleCheck modules(List<String> value) {
        put("modules", value);
        return this;
    }

    public String paths() {
        return read("paths", String.class);
    }

    public AnyRuleCheck paths(String value) {
        put("paths", value);
        return this;
    }
}
